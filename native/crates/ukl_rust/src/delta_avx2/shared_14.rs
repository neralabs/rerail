//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3925e6f4eee13b6f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: bool;
	let mut v17: u32;
	let mut v29: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = false;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v29 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8704), 352);
			v22 = fla((cx.fp as u64).wrapping_add(19968), 352);
			idaf8d52a5a81b6da(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v17, 0u32, a1, 1u32, a2);
			v24 = fla((cx.fp as u64).wrapping_add(62464), 352);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(62464), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(19968), &v1, 352);
			v27 = i689dccab788118f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v1, v27, splat64(v10 as u64), splat64(v10 as u64), splat(if v15 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v17, v32);
							v48 = fla((cx.fp as u64).wrapping_add(39168), 80);
							i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v47);
							v50 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v52 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(2u32 as u32));
							v53 = bsl_w(v43, v52, v33);
							v54 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v17, v32);
							i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, a0, v54);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v57 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(3u32 as u32));
							v58 = bsl_w(v43, v57, v34);
							v59 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
							v60 = v59;
							v61 = and_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = lt64s(a4, v53);
								v66 = eq64(a4, v53);
								v70 = bsl_r(v61, orr_r(v65, and_r(v66, lt64s(a5, v58))), v35);
								v72 = bsl_r(v61, ceq_r(v70, R([vdupq_n_u32(0); 1])), v59);
								(v75, v76) = (v72, v70);
								break 'b11;
							} else {
								(v75, v76) = (v59, v35);
								break 'b11;
							}
						}
						'b16: {
							v77 = v75;
							v78 = and_r(v43, v77);
							v79 = bic_r(v43, v78);
							v80 = any(&v79);
							if v80 {
								'b17: {
									v82 = ceq_r(v36, splat(4294967295u32 as u32));
									v83 = v82;
									v84 = bic_r(v79, v83);
									v85 = any(&v84);
									if v85 {
										v92 = lt64s(v53, v37);
										v93 = eq64(v53, v37);
										v97 = bsl_r(v84, orr_r(v92, and_r(v93, lt64s(v58, v38))), v82);
										v100 = v97;
										break 'b17;
									} else {
										v100 = v82;
										break 'b17;
									}
								}
								v101 = v100;
								v102 = and_r(v79, v101);
								v103 = bsl_r(v102, v32, v36);
								v104 = bsl_w(v102, v53, v37);
								v105 = bsl_w(v102, v58, v38);
								(v88, v89, v90) = (v103, v104, v105);
								break 'b16;
							} else {
								(v88, v89, v90) = (v36, v37, v38);
								break 'b16;
							}
						}
						if v44 {
							v107 = i689dccab788118f6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v43, v21);
							v108 = bsl_r(v43, v107, v32);
							(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v108, v53, v58, v76, v88, v89, v90);
							continue 'l4;
						} else {
							v29 = v88;
							break 'b3;
						}
					} else {
						v29 = v36;
						break 'b3;
					}
				} else {
					v29 = v36;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `order_rank_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i397390aa28f50eb7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v22: u32;
	let mut v19: u64;
	let mut v20: u32;
	'b3: {
		v0 = k;
		v6 = (cx.fp as u64).wrapping_add(7424);
		v7 = (cx.fp as u64).wrapping_add(12032);
		i964597a70e501e81(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v9 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 144);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 144);
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v13);
		v15 = (cx.fp as u64).wrapping_add(7560);
		v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
		if v16 {
			v22 = 0u32;
			break 'b3;
		} else {
			v19 = (cx.fp as u64).wrapping_add(7532);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	return v22;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39e548b77d9a722a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v379: bool;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<2>;
	let mut v439: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v469: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v404: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: u64;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v515: R<2>;
	let mut v519: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v428: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v219: bool;
	let mut v530: bool;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v599: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v635: R<1>;
	let mut v675: bool;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v690: R<2>;
	let mut v691: u64;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v699: R<2>;
	let mut v703: R<2>;
	let mut v711: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v657: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v725: bool;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: u64;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v846: bool;
	let mut v747: R<2>;
	let mut v751: R<2>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: bool;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v762: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v871: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v767: R<1>;
	let mut v768: R<2>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v787: R<2>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v891: R<1>;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v804: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v913: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v836: R<1>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = (l64(a0)[first(&v2) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v2, v33);
		v35 = (l64(a3)[first(&v2) & 7] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v2, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v2);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v2);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v50 = i1d72faa53618a710(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v2, v52);
			v54 = bic_r(v2, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v94 = i2b3a4c9171103d51(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = ia67468fa9d80331c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = i98a119ba36c847d7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v11 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = ic0d0a2592644b5fa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v11 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = ia67468fa9d80331c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b58: {
									v195 = fla((cx.fp as u64).wrapping_add(11520), 352);
									v196 = fla((cx.fp as u64).wrapping_add(22784), 352);
									v197 = (l64(a0)[first(&v150) & 7] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										id61d8b45614e2f26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla((cx.fp as u64).wrapping_add(68096), 352);
										cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v150, 352);
										break 'b58;
									} else {
										ib85df374d2de2588(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla((cx.fp as u64).wrapping_add(68096), 352);
										cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v150, 352);
										break 'b58;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v150, 352);
								v212 = i689dccab788118f6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v195);
								(v214, v215, v216, v217, v218) = (v150, v212, v149, splat(0u32 as u32), v148);
								'l64: loop {
									'b74: {
										v219 = any(&v214);
										if v219 {
											v228 = cne_r(v215, splat(4294967295u32 as u32));
											v229 = and_r(v214, v228);
											v230 = any(&v229);
											if v230 {
												'b91: {
													v233 = and_r(v229, v154);
													v234 = any(&v233);
													if v234 {
														'b99: {
															v237 = cge_r(v215, v164);
															v238 = v237;
															v239 = bic_r(v233, v238);
															v240 = any(&v239);
															if v240 {
																v250 = i5f2192e3a5b031fb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v239, a0, v143, v215);
																v252 = bsl_r(v239, ceq_r(v250, R([vdupq_n_u32(0); 1])), v237);
																v255 = v252;
																break 'b99;
															} else {
																v255 = v237;
																break 'b99;
															}
														}
														v256 = bsl_r(v233, v255, v135);
														v243 = v256;
														break 'b91;
													} else {
														v243 = v135;
														break 'b91;
													}
												}
												'b110: {
													v244 = v243;
													v245 = and_r(v229, v244);
													v246 = bic_r(v229, v245);
													v247 = bic_r(v246, v216);
													v248 = any(&v247);
													if v248 {
														v258 = icc4cd7bca7e173a1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, a0, a1, v50, v94, v215);
														v260 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
														v261 = and_r(v247, v260);
														v262 = orr_r(v245, v261);
														v263 = bic_r(v247, v262);
														v264 = bic_r(v263, v216);
														v265 = any(&v264);
														if v265 {
															'b126: {
																v274 = cne_r(v166, splat(4294967295u32 as u32));
																v275 = v274;
																v276 = and_r(v264, v275);
																v277 = any(&v276);
																if v277 {
																	v280 = lda_u64(v42, v276);
																	v281 = i59a2fd41a6eed33e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v276, a0, v280, v96, v50, v166, v94, v215, v194);
																	v283 = bsl_r(v276, ceq_r(v281, R([vdupq_n_u32(0); 1])), v274);
																	v286 = v283;
																	break 'b126;
																} else {
																	v286 = v274;
																	break 'b126;
																}
															}
															v287 = v286;
															v288 = and_r(v264, v287);
															v289 = orr_r(v262, v288);
															v290 = bic_r(v264, v289);
															v291 = bic_r(v290, v216);
															v292 = any(&v291);
															if v292 {
																v294 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v291, a0, a1, v215, splat((1i64 as i32) as u32), a3, a4, v217);
																v295 = bsl_r(v291, v294, v217);
																if a2 {
																	v298 = bsl_r(v291, v294, v218);
																	v299 = orr_r(v216, v291);
																	(v268, v269, v270) = (v299, v295, v298);
																	break 'b110;
																} else {
																	(v268, v269, v270) = (v216, v295, v218);
																	break 'b110;
																}
															} else {
																(v268, v269, v270) = (v216, v217, v218);
																break 'b110;
															}
														} else {
															(v268, v269, v270) = (v216, v217, v218);
															break 'b110;
														}
													} else {
														(v268, v269, v270) = (v216, v217, v218);
														break 'b110;
													}
												}
												v271 = bic_r(v229, v268);
												v272 = any(&v271);
												if v272 {
													v302 = i689dccab788118f6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v271, v195);
													v303 = bsl_r(v271, v302, v215);
													(v214, v215, v216, v217, v218) = (v271, v303, v268, v269, v270);
													continue 'l64;
												} else {
													(v221, v222, v223) = (v268, v269, v270);
													break 'b74;
												}
											} else {
												(v221, v222, v223) = (v216, v217, v218);
												break 'b74;
											}
										} else {
											(v221, v222, v223) = (v216, v217, v218);
											break 'b74;
										}
									}
									v224 = bic_r(v150, v221);
									v225 = any(&v224);
									if v225 {
										'b102: {
											v307 = cne_r(v166, splat(4294967295u32 as u32));
											v308 = and_r(v224, v307);
											v309 = bic_r(v224, v307);
											v310 = any(&v308);
											if v310 {
												v313 = i98a119ba36c847d7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v308, a0, a1, v166, a2, a3, a4, v222);
												v316 = v313;
												break 'b102;
											} else {
												v316 = splat(v11 as u32);
												break 'b102;
											}
										}
										v318 = bsl_r(v224, bsl_r(v309, v222, v316), v223);
										v319 = orr_r(v221, v224);
										(v104, v105, v106) = (v319, v318, v222);
										break 'b10;
									} else {
										(v104, v105, v106) = (v221, v223, v222);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v321 = lda_u64(v42, v107);
						v322 = add64(a0, splat64(208u64 as u64));
						v323 = i84d8b44f11017cc8(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v107, v321, v322, v50);
						v325 = cne_r(v323, splat(4294967295u32 as u32));
						v326 = and_r(v107, v325);
						v327 = any(&v326);
						if v327 {
							v330 = fla((cx.fp as u64).wrapping_add(35328), 48);
							cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v326, 48);
							v332 = fla((cx.fp as u64).wrapping_add(35336), 48);
							v333 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
							v335 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v323));
							v338 = lda_u32(add64(v333, cat_w(v335, R([vdupq_n_u32(0); 1]))), v326);
							cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v326, 48);
							v340 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
							v344 = lda_u32(add64(v340, cat_w(add_r(v335, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v326);
							v346 = cge_r(v338, v344);
							v347 = and_r(v326, v346);
							v348 = bsl_r(v347, splat(0u32 as u32), v105);
							v349 = orr_r(v104, v347);
							v350 = bic_r(v326, v349);
							v351 = any(&v350);
							if v351 {
								v360 = fla((cx.fp as u64).wrapping_add(40960), 48);
								cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v322), &v350, 48);
								v362 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
								v363 = fla((cx.fp as u64).wrapping_add(40984), 48);
								v364 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
								v369 = lda_u32(add64(v362, mul64(cat_w(add_r(v364, v323), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v350);
								v370 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v350, a0, v369);
								(v373, v374, v375, v376, v377, v378) = (v350, v338, v349, splat(v27 as u32), v106, v348);
								'l28: loop {
									'b40: {
										v379 = any(&v373);
										if v379 {
											v389 = clt_r(v374, v344);
											v390 = and_r(v373, v389);
											v391 = any(&v390);
											if v391 {
												'b53: {
													v394 = i3a907e5f98897440(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v390, a0, a1, v370, v374);
													v396 = ceq_r(v394, R([vdupq_n_u32(0); 1]));
													v397 = and_r(v390, v396);
													v398 = bic_r(v390, v397);
													v399 = bic_r(v398, v375);
													v400 = any(&v399);
													if v400 {
														v404 = lda_u64(add64(v370, splat64(600u64 as u64)), v399);
														v410 = lda_u32(add64(v370, add64(v404, cat_w(mul_r(splat(4u32 as u32), v374), R([vdupq_n_u32(0); 1])))), v399);
														v411 = bsl_r(v399, v410, v376);
														v412 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v399, a0, a1, v374, v411, a3, a4, v377);
														v413 = bsl_r(v399, v412, v377);
														if a2 {
															v423 = bsl_r(v399, v412, v378);
															v424 = orr_r(v375, v399);
															(v416, v417, v418, v419) = (v424, v411, v413, v423);
															break 'b53;
														} else {
															(v416, v417, v418, v419) = (v375, v411, v413, v378);
															break 'b53;
														}
													} else {
														(v416, v417, v418, v419) = (v375, v376, v377, v378);
														break 'b53;
													}
												}
												v420 = bic_r(v390, v416);
												v421 = any(&v420);
												if v421 {
													v428 = bsl_r(v420, add_r(v374, splat(1u32 as u32)), v374);
													(v373, v374, v375, v376, v377, v378) = (v420, v428, v416, v417, v418, v419);
													continue 'l28;
												} else {
													(v381, v382, v383) = (v416, v418, v419);
													break 'b40;
												}
											} else {
												(v381, v382, v383) = (v375, v377, v378);
												break 'b40;
											}
										} else {
											(v381, v382, v383) = (v375, v377, v378);
											break 'b40;
										}
									}
									v384 = bic_r(v350, v381);
									v385 = bsl_r(v384, v382, v383);
									v386 = orr_r(v381, v384);
									(v354, v355, v356) = (v386, v385, v382);
									break 'b25;
								}
							} else {
								(v354, v355, v356) = (v349, v348, v106);
								break 'b25;
							}
						} else {
							(v354, v355, v356) = (v104, v105, v106);
							break 'b25;
						}
					}
					v357 = bic_r(v107, v354);
					v358 = any(&v357);
					if v358 {
						v431 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v357, 48);
						v433 = fla((cx.fp as u64).wrapping_add(35360), 48);
						v434 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
						v435 = cle_r(v434, splat(1u32 as u32));
						v436 = v435;
						v437 = bic_r(v357, v436);
						v438 = fla((cx.fp as u64).wrapping_add(35364), 48);
						v439 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
						v443 = ceq_r(orr_r(v435, ceq_r(v439, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v444 = and_r(v357, v443);
						v445 = bsl_r(v444, splat(0u32 as u32), v355);
						v446 = orr_r(v354, v444);
						v447 = bic_r(v357, v446);
						v448 = any(&v447);
						if v448 {
							'b48: {
								v451 = lda_u64(v42, v447);
								v452 = mul_r(splat(8u32 as u32), v50);
								v458 = lda_u32(add64(v451, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v447);
								v459 = lda_u64(v42, v447);
								v465 = lda_u32(add64(v459, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v447);
								v466 = ic0d0a2592644b5fa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0, v458);
								v467 = lda_u64(v44, v447);
								v469 = lda_u32(add64(v467, v63), v447);
								v473 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v469.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v474 = bic_r(v447, v473);
								v476 = bsl_r(v474, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v477 = i62c0b96b5a435ea7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0);
								v478 = v476;
								v479 = i3e86321eef5f59a5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v478, v477);
								v480 = sub_r(R([vdupq_n_u32(0); 1]), v478);
								v481 = i3e86321eef5f59a5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v480, v477);
								v483 = ceq_r(v465, splat(4294967295u32 as u32));
								v484 = and_r(v447, v483);
								v485 = any(&v484);
								if v485 {
									v488 = ceq_r(v458, splat(4294967295u32 as u32));
									v491 = orr_r(v488, ceq_r(v481, R([vdupq_n_u32(0); 1])));
									v492 = and_r(v484, v491);
									v493 = bsl_r(v492, splat(0u32 as u32), v445);
									v494 = orr_r(v446, v492);
									v495 = bic_r(v484, v494);
									v496 = any(&v495);
									if v496 {
										'b61: {
											v505 = fla((cx.fp as u64).wrapping_add(11776), 352);
											v506 = fla((cx.fp as u64).wrapping_add(23040), 352);
											v507 = (l64(a0)[first(&v495) & 7] as u64);
											v509 = eq64(a0, splat64(v507 as u64));
											v510 = bic_r(v495, v509);
											v511 = any(&v510);
											if v511 {
												i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, a0, v458);
												v515 = fla((cx.fp as u64).wrapping_add(52736), 352);
												cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v495, 352);
												break 'b61;
											} else {
												i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v507, v458);
												v519 = fla((cx.fp as u64).wrapping_add(52736), 352);
												cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v495, 352);
												break 'b61;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v495, 352);
										v523 = i689dccab788118f6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v505);
										(v525, v526, v527, v528, v529) = (v495, v523, v494, v356, v493);
										'l65: loop {
											'b77: {
												v530 = any(&v525);
												if v530 {
													v540 = cne_r(v526, splat(4294967295u32 as u32));
													v541 = and_r(v525, v540);
													v542 = any(&v541);
													if v542 {
														'b94: {
															v545 = icc4cd7bca7e173a1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v541, a0, a1, v50, v458, v526);
															v546 = ceq_r(v545, R([vdupq_n_u32(0); 1]));
															v547 = v546;
															v548 = bic_r(v541, v547);
															v549 = any(&v548);
															if v549 {
																v552 = i34e8c76814f3c55e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, a1, v50, v526, (-1i64 as i32));
																v554 = bsl_r(v548, ceq_r(v552, R([vdupq_n_u32(0); 1])), v546);
																v557 = v554;
																break 'b94;
															} else {
																v557 = v546;
																break 'b94;
															}
														}
														'b113: {
															v558 = v557;
															v559 = and_r(v541, v558);
															v560 = bic_r(v541, v559);
															v561 = bic_r(v560, v527);
															v562 = any(&v561);
															if v562 {
																v564 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v561, a0, a1, v526, v480, a3, a4, v528);
																v565 = bsl_r(v561, v564, v528);
																if a2 {
																	v574 = bsl_r(v561, v564, v529);
																	v575 = orr_r(v527, v561);
																	(v568, v569, v570) = (v575, v565, v574);
																	break 'b113;
																} else {
																	(v568, v569, v570) = (v527, v565, v529);
																	break 'b113;
																}
															} else {
																(v568, v569, v570) = (v527, v528, v529);
																break 'b113;
															}
														}
														v571 = bic_r(v541, v568);
														v572 = any(&v571);
														if v572 {
															v578 = i689dccab788118f6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, v505);
															v579 = bsl_r(v571, v578, v526);
															(v525, v526, v527, v528, v529) = (v571, v579, v568, v569, v570);
															continue 'l65;
														} else {
															(v532, v533, v534) = (v568, v569, v570);
															break 'b77;
														}
													} else {
														(v532, v533, v534) = (v527, v528, v529);
														break 'b77;
													}
												} else {
													(v532, v533, v534) = (v527, v528, v529);
													break 'b77;
												}
											}
											v535 = bic_r(v495, v532);
											v536 = bsl_r(v535, v533, v534);
											v537 = orr_r(v532, v535);
											(v499, v500, v501) = (v537, v533, v536);
											break 'b48;
										}
									} else {
										(v499, v500, v501) = (v494, v356, v493);
										break 'b48;
									}
								} else {
									(v499, v500, v501) = (v446, v356, v445);
									break 'b48;
								}
							}
							v502 = bic_r(v447, v499);
							v503 = any(&v502);
							if v503 {
								'b66: {
									v582 = v479;
									v583 = and_r(v502, v582);
									v584 = bic_r(v502, v582);
									v585 = any(&v583);
									if v585 {
										v588 = ic0d0a2592644b5fa(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, a0, v465);
										v591 = v588;
										break 'b66;
									} else {
										v591 = splat(v11 as u32);
										break 'b66;
									}
								}
								v592 = bsl_r(v584, v466, v591);
								(v594, v595, v596, v597, v598) = (v502, v466, v499, v500, v501);
								'l71: loop {
									'b88: {
										v599 = any(&v594);
										if v599 {
											v608 = clt_r(v595, v592);
											v609 = and_r(v594, v608);
											v610 = any(&v609);
											if v610 {
												'b105: {
													v613 = i5f2192e3a5b031fb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v609, a0, v465, v595);
													v614 = ceq_r(v613, R([vdupq_n_u32(0); 1]));
													v615 = v614;
													v616 = bic_r(v609, v615);
													v617 = any(&v616);
													if v617 {
														v620 = icc4cd7bca7e173a1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v616, a0, a1, v50, v465, v595);
														v622 = bsl_r(v616, ceq_r(v620, R([vdupq_n_u32(0); 1])), v614);
														v625 = v622;
														break 'b105;
													} else {
														v625 = v614;
														break 'b105;
													}
												}
												'b123: {
													v626 = v625;
													v627 = bic_r(v609, v626);
													v628 = any(&v627);
													if v628 {
														v630 = i34e8c76814f3c55e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v627, a0, a1, v50, v595, (1i64 as i32));
														v632 = bsl_r(v627, ceq_r(v630, R([vdupq_n_u32(0); 1])), v625);
														v635 = v632;
														break 'b123;
													} else {
														v635 = v625;
														break 'b123;
													}
												}
												'b136: {
													v636 = v635;
													v637 = and_r(v609, v636);
													v638 = bic_r(v609, v637);
													v639 = bic_r(v638, v596);
													v640 = any(&v639);
													if v640 {
														v642 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v639, a0, a1, v595, v478, a3, a4, v597);
														v643 = bsl_r(v639, v642, v597);
														if a2 {
															v652 = bsl_r(v639, v642, v598);
															v653 = orr_r(v596, v639);
															(v646, v647, v648) = (v653, v643, v652);
															break 'b136;
														} else {
															(v646, v647, v648) = (v596, v643, v598);
															break 'b136;
														}
													} else {
														(v646, v647, v648) = (v596, v597, v598);
														break 'b136;
													}
												}
												v649 = bic_r(v609, v646);
												v650 = any(&v649);
												if v650 {
													v657 = bsl_r(v649, add_r(v595, splat(1u32 as u32)), v595);
													(v594, v595, v596, v597, v598) = (v649, v657, v646, v647, v648);
													continue 'l71;
												} else {
													(v601, v602, v603) = (v646, v647, v648);
													break 'b88;
												}
											} else {
												(v601, v602, v603) = (v596, v597, v598);
												break 'b88;
											}
										} else {
											(v601, v602, v603) = (v596, v597, v598);
											break 'b88;
										}
									}
									v604 = bic_r(v502, v601);
									v605 = any(&v604);
									if v605 {
										v660 = ceq_r(v458, splat(4294967295u32 as u32));
										v663 = orr_r(v660, ceq_r(v481, R([vdupq_n_u32(0); 1])));
										v664 = and_r(v604, v663);
										v665 = bsl_r(v664, v602, v603);
										v666 = orr_r(v601, v664);
										v667 = bic_r(v604, v666);
										v668 = any(&v667);
										if v668 {
											(v673, v674) = (v667, v465);
											'l116: loop {
												'b131: {
													v675 = any(&v673);
													if v675 {
														v682 = cne_r(v674, splat(4294967295u32 as u32));
														v685 = and_r(v682, cne_r(v674, v458));
														v686 = and_r(v673, v685);
														v687 = any(&v686);
														if v687 {
															'b145: {
																v690 = fla((cx.fp as u64).wrapping_add(12032), 80);
																v691 = (l64(a0)[first(&v686) & 7] as u64);
																v693 = eq64(a0, splat64(v691 as u64));
																v694 = bic_r(v686, v693);
																v695 = any(&v694);
																if v695 {
																	i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, a0, v674);
																	v699 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v686, 80);
																	break 'b145;
																} else {
																	i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, v691, v674);
																	v703 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v686, 80);
																	break 'b145;
																}
															}
															v707 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v708 = bsl_r(v686, v707, v674);
															v709 = bic_r(v686, v666);
															(v673, v674) = (v709, v708);
															continue 'l116;
														} else {
															break 'b131;
														}
													} else {
														break 'b131;
													}
												}
												'b147: {
													v678 = ceq_r(v674, v458);
													v679 = and_r(v667, v678);
													v680 = any(&v679);
													if v680 {
														v711 = bsl_r(v679, v465, v674);
														(v720, v721, v722, v723, v724) = (v679, v711, v666, v602, v665);
														'l146: loop {
															'b154: {
																v725 = any(&v720);
																if v725 {
																	v732 = cne_r(v721, v458);
																	v733 = and_r(v720, v732);
																	v734 = any(&v733);
																	if v734 {
																		'b160: {
																			v737 = fla((cx.fp as u64).wrapping_add(12032), 80);
																			v738 = fla((cx.fp as u64).wrapping_add(14592), 80);
																			v739 = (l64(a0)[first(&v733) & 7] as u64);
																			v741 = eq64(a0, splat64(v739 as u64));
																			v742 = bic_r(v733, v741);
																			v743 = any(&v742);
																			if v743 {
																				i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, a0, v721);
																				v747 = fla((cx.fp as u64).wrapping_add(44032), 80);
																				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v733, 80);
																				break 'b160;
																			} else {
																				i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v739, v721);
																				v751 = fla((cx.fp as u64).wrapping_add(44032), 80);
																				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v733, 80);
																				break 'b160;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v733, 80);
																		v755 = i48ef3712f3341d1e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v737);
																		(v757, v758, v759, v760, v761) = (v733, splat(0u32 as u32), v722, v723, v724);
																		'l164: loop {
																			'b172: {
																				v762 = any(&v757);
																				if v762 {
																					v773 = clt_r(v758, v755);
																					v774 = and_r(v757, v773);
																					v775 = any(&v774);
																					if v775 {
																						'b178: {
																							v778 = id1b59d1f5cbd0109(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v774, a0, v737, v758);
																							v779 = ceq_r(v778, splat(4294967295u32 as u32));
																							v781 = orr_r(v779, cge_r(v778, v466));
																							v782 = v781;
																							v783 = bic_r(v774, v782);
																							v784 = any(&v783);
																							if v784 {
																								v787 = fla((cx.fp as u64).wrapping_add(12084), 80);
																								v788 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																								v789 = i5f2192e3a5b031fb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v783, a0, v788, v778);
																								v791 = bsl_r(v783, ceq_r(v789, R([vdupq_n_u32(0); 1])), v781);
																								v794 = v791;
																								break 'b178;
																							} else {
																								v794 = v781;
																								break 'b178;
																							}
																						}
																						'b184: {
																							v795 = v794;
																							v796 = bic_r(v774, v795);
																							v797 = any(&v796);
																							if v797 {
																								v799 = icc4cd7bca7e173a1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v796, a0, a1, v50, v458, v778);
																								v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 1])), v794);
																								v804 = v801;
																								break 'b184;
																							} else {
																								v804 = v794;
																								break 'b184;
																							}
																						}
																						'b192: {
																							v805 = v804;
																							v806 = bic_r(v774, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = i34e8c76814f3c55e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v806, a0, a1, v50, v778, (-1i64 as i32));
																								v811 = bsl_r(v806, ceq_r(v809, R([vdupq_n_u32(0); 1])), v804);
																								v814 = v811;
																								break 'b192;
																							} else {
																								v814 = v804;
																								break 'b192;
																							}
																						}
																						'b199: {
																							v815 = v814;
																							v816 = and_r(v774, v815);
																							v817 = bic_r(v774, v816);
																							v818 = bic_r(v817, v759);
																							v819 = any(&v818);
																							if v819 {
																								v821 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v818, a0, a1, v778, v480, a3, a4, v760);
																								v822 = bsl_r(v818, v821, v760);
																								if a2 {
																									v831 = bsl_r(v818, v821, v761);
																									v832 = orr_r(v759, v818);
																									(v825, v826, v827) = (v832, v822, v831);
																									break 'b199;
																								} else {
																									(v825, v826, v827) = (v759, v822, v761);
																									break 'b199;
																								}
																							} else {
																								(v825, v826, v827) = (v759, v760, v761);
																								break 'b199;
																							}
																						}
																						v828 = bic_r(v774, v825);
																						v829 = any(&v828);
																						if v829 {
																							v836 = bsl_r(v828, add_r(v758, splat(1u32 as u32)), v758);
																							(v757, v758, v759, v760, v761) = (v828, v836, v825, v826, v827);
																							continue 'l164;
																						} else {
																							(v764, v765, v766) = (v825, v826, v827);
																							break 'b172;
																						}
																					} else {
																						(v764, v765, v766) = (v759, v760, v761);
																						break 'b172;
																					}
																				} else {
																					(v764, v765, v766) = (v759, v760, v761);
																					break 'b172;
																				}
																			}
																			v767 = bic_r(v733, v764);
																			v768 = fla((cx.fp as u64).wrapping_add(12084), 80);
																			v769 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																			v770 = bsl_r(v767, v769, v721);
																			(v720, v721, v722, v723, v724) = (v767, v770, v764, v765, v766);
																			continue 'l146;
																		}
																	} else {
																		break 'b154;
																	}
																} else {
																	break 'b154;
																}
															}
															v727 = bic_r(v679, v722);
															v728 = bsl_r(v727, v723, v724);
															v729 = orr_r(v722, v727);
															(v714, v715, v716) = (v729, v723, v728);
															break 'b147;
														}
													} else {
														(v714, v715, v716) = (v666, v602, v665);
														break 'b147;
													}
												}
												v717 = bic_r(v667, v714);
												v718 = any(&v717);
												if v718 {
													(v841, v842, v843, v844, v845) = (v717, splat(0u32 as u32), v714, v715, v716);
													'l155: loop {
														'b163: {
															v846 = any(&v841);
															if v846 {
																v855 = clt_r(v842, v466);
																v856 = and_r(v841, v855);
																v857 = any(&v856);
																if v857 {
																	'b169: {
																		v860 = i5f2192e3a5b031fb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v856, a0, v458, v842);
																		v861 = ceq_r(v860, R([vdupq_n_u32(0); 1]));
																		v862 = v861;
																		v863 = bic_r(v856, v862);
																		v864 = any(&v863);
																		if v864 {
																			v867 = i5f2192e3a5b031fb(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v863, a0, v465, v842);
																			v868 = bsl_r(v863, v867, v861);
																			v871 = v868;
																			break 'b169;
																		} else {
																			v871 = v861;
																			break 'b169;
																		}
																	}
																	'b177: {
																		v872 = v871;
																		v873 = bic_r(v856, v872);
																		v874 = any(&v873);
																		if v874 {
																			v876 = icc4cd7bca7e173a1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v873, a0, a1, v50, v458, v842);
																			v878 = bsl_r(v873, ceq_r(v876, R([vdupq_n_u32(0); 1])), v871);
																			v881 = v878;
																			break 'b177;
																		} else {
																			v881 = v871;
																			break 'b177;
																		}
																	}
																	'b183: {
																		v882 = v881;
																		v883 = bic_r(v856, v882);
																		v884 = any(&v883);
																		if v884 {
																			v886 = i34e8c76814f3c55e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v883, a0, a1, v50, v842, (-1i64 as i32));
																			v888 = bsl_r(v883, ceq_r(v886, R([vdupq_n_u32(0); 1])), v881);
																			v891 = v888;
																			break 'b183;
																		} else {
																			v891 = v881;
																			break 'b183;
																		}
																	}
																	'b191: {
																		v892 = v891;
																		v893 = and_r(v856, v892);
																		v894 = bic_r(v856, v893);
																		v895 = bic_r(v894, v843);
																		v896 = any(&v895);
																		if v896 {
																			v898 = id18992bec05c477b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v895, a0, a1, v842, v480, a3, a4, v844);
																			v899 = bsl_r(v895, v898, v844);
																			if a2 {
																				v908 = bsl_r(v895, v898, v845);
																				v909 = orr_r(v843, v895);
																				(v902, v903, v904) = (v909, v899, v908);
																				break 'b191;
																			} else {
																				(v902, v903, v904) = (v843, v899, v845);
																				break 'b191;
																			}
																		} else {
																			(v902, v903, v904) = (v843, v844, v845);
																			break 'b191;
																		}
																	}
																	v905 = bic_r(v856, v902);
																	v906 = any(&v905);
																	if v906 {
																		v913 = bsl_r(v905, add_r(v842, splat(1u32 as u32)), v842);
																		(v841, v842, v843, v844, v845) = (v905, v913, v902, v903, v904);
																		continue 'l155;
																	} else {
																		(v848, v849, v850) = (v902, v903, v904);
																		break 'b163;
																	}
																} else {
																	(v848, v849, v850) = (v843, v844, v845);
																	break 'b163;
																}
															} else {
																(v848, v849, v850) = (v843, v844, v845);
																break 'b163;
															}
														}
														v851 = bic_r(v717, v848);
														v852 = bsl_r(v851, v849, v850);
														v59 = v852;
														break 'b5;
													}
												} else {
													v59 = v716;
													break 'b5;
												}
											}
										} else {
											v59 = v665;
											break 'b5;
										}
									} else {
										v59 = v603;
										break 'b5;
									}
								}
							} else {
								v59 = v501;
								break 'b5;
							}
						} else {
							v59 = v445;
							break 'b5;
						}
					} else {
						v59 = v355;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = i9b2f35acd74c7f7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39fbbdad9a06f410(cx: Cx) {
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
	i46425d836a9d9c69(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a36eefa97d2c92e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v189: R<1>;
	let mut v194: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: u64;
	let mut v212: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v296: bool;
	let mut v259: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v323: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v273: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v332: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = ic7299882d5c7787c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = clt_r(v137, splat(v133 as u32));
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								v156 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v137));
								v157 = add_r(v156, splat(4u32 as u32));
								v160 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v157), 1);
								v161 = add_r(v156, splat(8u32 as u32));
								v164 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v161), 1);
								v166 = bsl_r(v151, add_r(v138, v160), v138);
								v169 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v156), 1);
								v172 = bsl_r(v151, add_r(v139, mul_r(v160, v169)), v139);
								v173 = cgt_r(v160, splat(0u32 as u32));
								v174 = and_r(v164, splat(65535u32 as u32));
								v177 = and_r(v173, cgt_r(v174, v140));
								v178 = and_r(v151, v177);
								v179 = bsl_r(v178, v174, v140);
								v183 = bsl_r(v151, add_r(v141, mul_r(v160, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v141);
								v184 = bic_r(v151, v125);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137, v138, v139, v140, v141) = (v184, v189, v166, v172, v179, v183);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v183, v166, v172, v179);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v192, v193) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b26: {
							v194 = any(&v192);
							if v194 {
								v217 = clt_r(v193, mul_r(splat(2u32 as u32), v144));
								v218 = and_r(v192, v217);
								v219 = any(&v218);
								if v219 {
									v223 = bsl_r(v218, mul_r(v193, splat(2u32 as u32)), v193);
									v224 = bic_r(v218, v125);
									(v192, v193) = (v224, v223);
									continue 'l21;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v198 = 1200u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v199 = (!7u32);
						v200 = (v198 & v199);
						v202 = add_r(splat(v200 as u32), mul_r(splat(8u32 as u32), v193));
						v203 = mul_r(splat(4u32 as u32), v145);
						v204 = add_r(v202, v203);
						v207 = and_r(add_r(add_r(v204, v203), splat(7u32 as u32)), splat(v199 as u32));
						v209 = add_r(v207, mul_r(splat(4u32 as u32), v146));
						v211 = (l64(cat_w(v209, R([vdupq_n_u32(0); 1])))[first(&v126) & 7] as u64);
						v212 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, v211);
						if ((!v212)) {
							return ;
						} else {
							if v127 {
								(v231, v232, v233, v234) = (v126, splat(0u32 as u32), splat(0u32 as u32), v207);
								'l31: loop {
									'b36: {
										v235 = any(&v231);
										if v235 {
											v238 = clt_r(v232, splat(v133 as u32));
											v239 = and_r(v231, v238);
											v240 = any(&v239);
											if v240 {
												v244 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v232));
												v246 = add64(splat64(v132 as u64), cat_w(v244, R([vdupq_n_u32(0); 1])));
												v247 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v239, v244), 1);
												v248 = add_r(v244, splat(4u32 as u32));
												v251 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v239, v248), 1);
												{ let i = words1(v244); stj_u32(v239, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												(v255, v256, v257, v258) = (v239, splat(0u32 as u32), v233, v234);
												'l37: loop {
													'b47: {
														v259 = any(&v255);
														if v259 {
															v267 = clt_r(v256, v251);
															v268 = and_r(v255, v267);
															v269 = any(&v268);
															if v269 {
																v273 = add_r(v202, mul_r(splat(4u32 as u32), v257));
																{ let i = words1(v273); stj_u32(v268, v258, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v278 = bsl_r(v268, add_r(v257, splat(1u32 as u32)), v257);
																v281 = bsl_r(v268, add_r(v258, mul_r(splat(4u32 as u32), v247)), v258);
																v282 = bic_r(v268, v125);
																v283 = any(&v282);
																if v283 {
																	v287 = bsl_r(v282, add_r(v256, splat(1u32 as u32)), v256);
																	(v255, v256, v257, v258) = (v282, v287, v278, v281);
																	continue 'l37;
																} else {
																	(v261, v262) = (v278, v281);
																	break 'b47;
																}
															} else {
																(v261, v262) = (v257, v258);
																break 'b47;
															}
														} else {
															(v261, v262) = (v257, v258);
															break 'b47;
														}
													}
													v263 = bic_r(v239, v125);
													v264 = any(&v263);
													if v264 {
														v291 = bsl_r(v263, add_r(v232, splat(1u32 as u32)), v232);
														(v231, v232, v233, v234) = (v263, v291, v261, v262);
														continue 'l31;
													} else {
														(v294, v295) = (v126, splat(0u32 as u32));
														break 'b36;
													}
												}
											} else {
												(v294, v295) = (v126, splat(0u32 as u32));
												break 'b36;
											}
										} else {
											(v294, v295) = (v126, splat(0u32 as u32));
											break 'b36;
										}
									}
									'l36: loop {
										'b44: {
											v296 = any(&v294);
											if v296 {
												v317 = clt_r(v295, mul_r(splat(2u32 as u32), v193));
												v318 = and_r(v294, v317);
												v319 = any(&v318);
												if v319 {
													v323 = add_r(splat(v200 as u32), mul_r(splat(4u32 as u32), v295));
													{ let i = words1(v323); stj_u32(v318, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v327 = bic_r(v318, v125);
													v328 = any(&v327);
													if v328 {
														v332 = bsl_r(v327, add_r(v295, splat(1u32 as u32)), v295);
														(v294, v295) = (v327, v332);
														continue 'l36;
													} else {
														break 'b44;
													}
												} else {
													break 'b44;
												}
											} else {
												break 'b44;
											}
										}
										(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
										(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v126)] as u32));
										(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v126)] as u32));
										(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v126)] as u32));
										(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v200);
										(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v202)[last(&v126)] as u32));
										(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v126)] as u32));
										(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v126)] as u32));
										return ;
									}
								}
							} else {
								return ;
							}
						}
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

/// `wv_ends_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a64b358151b10ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a83daf59f78bb2e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	v0 = k;
	v17 = fla((cx.fp as u64).wrapping_add(3840), 32);
	v19 = ceq_r(a2, splat(0u32 as u32));
	v20 = bic_r(v0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v20, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64).wrapping_add(3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(3844), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(3848), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64).wrapping_add(3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(3852), 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64).wrapping_add(3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(3856), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(3860), 32);
	v32 = lda_u64(a0, v0);
	v34 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v35 = add_r(v34, a1);
	v37 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v39 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v49 = lda_u32(add64(v32, cat_w(add_r(add_r(v37, mul_r(add_r(mul_r(add_r(mul_r(v35, v39), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v49, a2), |j| (((cx.fp as u64).wrapping_add(3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(3864), 32);
	v54 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v56 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v58 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v54, mul_r(add_r(mul_r(v56, v58), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(3868), 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(3840), &v0, 32);
	return ;
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a907e5f98897440(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v43: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	'b4: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v19 = false;
		v20 = (l64(a0)[first(&v2) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = (l64(a2)[first(&v2) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			(v36, v37, v38, v39, v40, v41, v42) = (v2, splat(0u32 as u32), splat(v9 as u32), splat(v9 as u32), splat(if v19 { u32::MAX } else { 0 }), v7, splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v43 = any(&v36);
					if v43 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v36);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
						v56 = bsl_r(v36, v55, v38);
						v58 = clt_r(v37, v56);
						v59 = and_r(v36, v58);
						v60 = any(&v59);
						if v60 {
							'b12: {
								v67 = bsl_r(v59, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v37)))), v39);
								v68 = lda_u64(v50, v59);
								v69 = cat_w(v67, R([vdupq_n_u32(0); 1]));
								v71 = lda_u32(add64(v68, v69), v59);
								v73 = ceq_r(v71, splat(3u32 as u32));
								v74 = and_r(v59, v73);
								v75 = bic_r(v59, v73);
								v76 = any(&v74);
								if v76 {
									v79 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a2, a3, v37);
									v80 = lda_u64(v50, v74);
									v84 = lda_u32(add64(v80, cat_w(add_r(v67, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
									v87 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v89 = ne64(v79, v87);
									v90 = and_r(v74, v89);
									v91 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v40);
									v92 = orr_r(v41, v90);
									(v95, v96) = (v91, v92);
									break 'b12;
								} else {
									(v95, v96) = (v40, v41);
									break 'b12;
								}
							}
							'b17: {
								v97 = any(&v75);
								if v97 {
									'b18: {
										v99 = lda_u64(v50, v75);
										v101 = lda_u32(add64(v99, v69), v75);
										v102 = ceq_r(v101, splat(2u32 as u32));
										v104 = orr_r(v102, ceq_r(v101, splat(4u32 as u32)));
										v107 = bsl_r(v75, orr_r(v104, ceq_r(v101, splat(5u32 as u32))), v42);
										v108 = v107;
										v109 = and_r(v75, v108);
										v110 = any(&v109);
										if v110 {
											v119 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a2, a3, v37);
											v120 = ibd57d9ca33b74d7e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a0, v67);
											v122 = bsl_r(v109, ne64(v119, v120), v107);
											v125 = v122;
											break 'b18;
										} else {
											v125 = v107;
											break 'b18;
										}
									}
									v126 = v125;
									v127 = and_r(v75, v126);
									v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v95);
									v129 = orr_r(v96, v127);
									(v113, v114, v115) = (v129, v128, v107);
									break 'b17;
								} else {
									(v113, v114, v115) = (v96, v95, v42);
									break 'b17;
								}
							}
							v116 = bic_r(v59, v113);
							v117 = any(&v116);
							if v117 {
								v132 = bsl_r(v116, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40, v41, v42) = (v116, v132, v56, v67, v114, v113, v115);
								continue 'l3;
							} else {
								(v45, v46) = (v113, v114);
								break 'b9;
							}
						} else {
							(v45, v46) = (v41, v40);
							break 'b9;
						}
					} else {
						(v45, v46) = (v41, v40);
						break 'b9;
					}
				}
				v47 = bic_r(v2, v45);
				v48 = bsl_r(v47, splat(if true { u32::MAX } else { 0 }), v46);
				v34 = v48;
				break 'b4;
			}
		} else {
			v32 = ia4a5e462a88e356b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v20, a1, v24, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3aa6023789a576d3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v24: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v24 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v31 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v24, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
		v32 = i036a6c2f0593755c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v31, splat(a4 as u32));
		v34 = add64(a0, cat_w(v32, R([vdupq_n_u32(0); 1])));
		v35 = lda_u32(v34, v2);
		v36 = ceq_r(v35, splat(6u32 as u32));
		v40 = ceq_r(orr_r(v36, ceq_r(v35, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
		v41 = and_r(v2, v40);
		v42 = bic_r(v2, v41);
		v43 = any(&v42);
		if v43 {
			v45 = lda_u32(v34, v42);
			v47 = ceq_r(v45, splat(8u32 as u32));
			v48 = and_r(v42, v47);
			v49 = bsl_r(v48, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v50 = orr_r(v41, v48);
			v51 = bic_r(v42, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = if1d5944a48cded72(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v51, a0, v31);
					v59 = ceq_r(v57, splat(0u32 as u32));
					v60 = and_r(v51, v59);
					v61 = bic_r(v51, v59);
					v62 = any(&v60);
					if v62 {
						v66 = lda_u32(add64(a0, splat64(488u64 as u64)), v60);
						v71 = lda_u32(add64(a0, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v60);
						v75 = lda_u32(add64(a0, cat_w(add_r(v71, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v60);
						v78 = v75;
						break 'b8;
					} else {
						v78 = splat(v12 as u32);
						break 'b8;
					}
				}
				'b13: {
					v79 = any(&v61);
					if v79 {
						'b14: {
							v84 = lda_u32(add64(a0, cat_w(add_r(v32, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v61);
							v85 = i1d72faa53618a710(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, v84);
							v86 = bsl_r(v61, v85, splat(4294967295u32 as u32));
							v87 = ceq_r(v86, splat(4294967295u32 as u32));
							v88 = v87;
							v89 = bic_r(v61, v88);
							v90 = any(&v89);
							if v90 {
								v106 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v89);
								v108 = bsl_r(v89, ceq_r(v106, splat(4294967295u32 as u32)), v87);
								v111 = v108;
								break 'b14;
							} else {
								v111 = v87;
								break 'b14;
							}
						}
						v112 = v111;
						v113 = and_r(v61, v112);
						v114 = bsl_r(v113, splat(4294967293u32 as u32), v49);
						v115 = orr_r(v50, v113);
						v116 = bic_r(v61, v115);
						v117 = any(&v116);
						if v117 {
							v125 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v116);
							v126 = bsl_r(v116, v125, v78);
							(v93, v94, v95, v96) = (v115, v126, v114, v86);
							break 'b13;
						} else {
							(v93, v94, v95, v96) = (v115, v78, v114, v86);
							break 'b13;
						}
					} else {
						(v93, v94, v95, v96) = (v50, v78, v49, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v97 = bic_r(v51, v93);
				v98 = any(&v97);
				if v98 {
					v129 = ceq_r(v94, splat(4294967295u32 as u32));
					v130 = v129;
					v131 = bic_r(v97, v130);
					v135 = orr_r(v129, cne_r(R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
					v136 = and_r(v97, v135);
					v137 = bsl_r(v136, splat(4294967295u32 as u32), v95);
					v138 = orr_r(v93, v136);
					v139 = bic_r(v97, v138);
					v140 = any(&v139);
					if v140 {
						'b23: {
							v143 = cne_r(v96, splat(4294967295u32 as u32));
							v144 = v143;
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								v152 = lda_u32(add64(a0, cat_w(add_r(v32, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v145);
								v155 = bsl_r(v145, cne_r(and_r(v152, splat(16777216u32 as u32)), splat(0u32 as u32)), v143);
								v158 = v155;
								break 'b23;
							} else {
								v158 = v143;
								break 'b23;
							}
						}
						'b28: {
							v159 = v158;
							v160 = and_r(v139, v159);
							v161 = any(&v160);
							if v161 {
								'b29: {
									v169 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v160);
									v171 = ceq_r(v169, splat(4294967295u32 as u32));
									v172 = bic_r(v160, v171);
									v173 = any(&v172);
									if v173 {
										v187 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v172);
										v188 = bsl_r(v172, v187, splat(4294967295u32 as u32));
										v191 = v188;
										break 'b29;
									} else {
										v191 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v192 = ceq_r(v191, splat(4294967295u32 as u32));
								v193 = v192;
								v194 = bic_r(v160, v193);
								v198 = orr_r(v192, cne_r(R(core::array::from_fn(|r| vshlq_u32(v191.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
								v199 = and_r(v160, v198);
								v200 = bsl_r(v199, splat(4294967292u32 as u32), v137);
								v201 = orr_r(v138, v199);
								(v176, v177) = (v201, v200);
								break 'b28;
							} else {
								(v176, v177) = (v138, v137);
								break 'b28;
							}
						}
						v178 = bic_r(v139, v176);
						v179 = any(&v178);
						if v179 {
							v204 = bsl_r(v178, and_r(v94, splat(7)), v177);
							v55 = v204;
							break 'b5;
						} else {
							v55 = v177;
							break 'b5;
						}
					} else {
						v55 = v137;
						break 'b5;
					}
				} else {
					v55 = v95;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b05639a281b0cd2(cx: Cx) {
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
	ia4265c7a36113724(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sha_block`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b16096fa3025ef5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v11: R<1>;
	let mut v82: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u64;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v277: R<2>;
	let mut v279: u64;
	let mut v285: u32;
	let mut v293: u32;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v309: u32;
	let mut v312: u64;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: u64;
	let mut v344: R<2>;
	let mut v347: u64;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: u64;
	let mut v355: R<1>;
	let mut v377: u32;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v464: u32;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	v11 = k;
	v82 = 0u32;
	v106 = (cx.fp as u64).wrapping_add(1280);
	core::ptr::write_bytes((v106 as u64) as *mut u8, 0, 256);
	(((v106 as u64)) as *mut u32).write_unaligned(1116352408u32);
	v109 = (cx.fp as u64).wrapping_add(1284);
	(((v109 as u64)) as *mut u32).write_unaligned(1899447441u32);
	v111 = (cx.fp as u64).wrapping_add(1288);
	(((v111 as u64)) as *mut u32).write_unaligned(3049323471u32);
	v113 = (cx.fp as u64).wrapping_add(1292);
	(((v113 as u64)) as *mut u32).write_unaligned(3921009573u32);
	v115 = (cx.fp as u64).wrapping_add(1296);
	(((v115 as u64)) as *mut u32).write_unaligned(961987163u32);
	v117 = (cx.fp as u64).wrapping_add(1300);
	(((v117 as u64)) as *mut u32).write_unaligned(1508970993u32);
	v119 = (cx.fp as u64).wrapping_add(1304);
	(((v119 as u64)) as *mut u32).write_unaligned(2453635748u32);
	v121 = (cx.fp as u64).wrapping_add(1308);
	(((v121 as u64)) as *mut u32).write_unaligned(2870763221u32);
	v123 = (cx.fp as u64).wrapping_add(1312);
	(((v123 as u64)) as *mut u32).write_unaligned(3624381080u32);
	v125 = (cx.fp as u64).wrapping_add(1316);
	(((v125 as u64)) as *mut u32).write_unaligned(310598401u32);
	v127 = (cx.fp as u64).wrapping_add(1320);
	(((v127 as u64)) as *mut u32).write_unaligned(607225278u32);
	v129 = (cx.fp as u64).wrapping_add(1324);
	(((v129 as u64)) as *mut u32).write_unaligned(1426881987u32);
	v131 = (cx.fp as u64).wrapping_add(1328);
	(((v131 as u64)) as *mut u32).write_unaligned(1925078388u32);
	v133 = (cx.fp as u64).wrapping_add(1332);
	(((v133 as u64)) as *mut u32).write_unaligned(2162078206u32);
	v135 = (cx.fp as u64).wrapping_add(1336);
	(((v135 as u64)) as *mut u32).write_unaligned(2614888103u32);
	v137 = (cx.fp as u64).wrapping_add(1340);
	(((v137 as u64)) as *mut u32).write_unaligned(3248222580u32);
	v139 = (cx.fp as u64).wrapping_add(1344);
	(((v139 as u64)) as *mut u32).write_unaligned(3835390401u32);
	v141 = (cx.fp as u64).wrapping_add(1348);
	(((v141 as u64)) as *mut u32).write_unaligned(4022224774u32);
	v143 = (cx.fp as u64).wrapping_add(1352);
	(((v143 as u64)) as *mut u32).write_unaligned(264347078u32);
	v145 = (cx.fp as u64).wrapping_add(1356);
	(((v145 as u64)) as *mut u32).write_unaligned(604807628u32);
	v147 = (cx.fp as u64).wrapping_add(1360);
	(((v147 as u64)) as *mut u32).write_unaligned(770255983u32);
	v149 = (cx.fp as u64).wrapping_add(1364);
	(((v149 as u64)) as *mut u32).write_unaligned(1249150122u32);
	v151 = (cx.fp as u64).wrapping_add(1368);
	(((v151 as u64)) as *mut u32).write_unaligned(1555081692u32);
	v153 = (cx.fp as u64).wrapping_add(1372);
	(((v153 as u64)) as *mut u32).write_unaligned(1996064986u32);
	v155 = (cx.fp as u64).wrapping_add(1376);
	(((v155 as u64)) as *mut u32).write_unaligned(2554220882u32);
	v157 = (cx.fp as u64).wrapping_add(1380);
	(((v157 as u64)) as *mut u32).write_unaligned(2821834349u32);
	v159 = (cx.fp as u64).wrapping_add(1384);
	(((v159 as u64)) as *mut u32).write_unaligned(2952996808u32);
	v161 = (cx.fp as u64).wrapping_add(1388);
	(((v161 as u64)) as *mut u32).write_unaligned(3210313671u32);
	v163 = (cx.fp as u64).wrapping_add(1392);
	(((v163 as u64)) as *mut u32).write_unaligned(3336571891u32);
	v165 = (cx.fp as u64).wrapping_add(1396);
	(((v165 as u64)) as *mut u32).write_unaligned(3584528711u32);
	v167 = (cx.fp as u64).wrapping_add(1400);
	(((v167 as u64)) as *mut u32).write_unaligned(113926993u32);
	v169 = (cx.fp as u64).wrapping_add(1404);
	(((v169 as u64)) as *mut u32).write_unaligned(338241895u32);
	v171 = (cx.fp as u64).wrapping_add(1408);
	(((v171 as u64)) as *mut u32).write_unaligned(666307205u32);
	v173 = (cx.fp as u64).wrapping_add(1412);
	(((v173 as u64)) as *mut u32).write_unaligned(773529912u32);
	v175 = (cx.fp as u64).wrapping_add(1416);
	(((v175 as u64)) as *mut u32).write_unaligned(1294757372u32);
	v177 = (cx.fp as u64).wrapping_add(1420);
	(((v177 as u64)) as *mut u32).write_unaligned(1396182291u32);
	v179 = (cx.fp as u64).wrapping_add(1424);
	(((v179 as u64)) as *mut u32).write_unaligned(1695183700u32);
	v181 = (cx.fp as u64).wrapping_add(1428);
	(((v181 as u64)) as *mut u32).write_unaligned(1986661051u32);
	v183 = (cx.fp as u64).wrapping_add(1432);
	(((v183 as u64)) as *mut u32).write_unaligned(2177026350u32);
	v185 = (cx.fp as u64).wrapping_add(1436);
	(((v185 as u64)) as *mut u32).write_unaligned(2456956037u32);
	v187 = (cx.fp as u64).wrapping_add(1440);
	(((v187 as u64)) as *mut u32).write_unaligned(2730485921u32);
	v189 = (cx.fp as u64).wrapping_add(1444);
	(((v189 as u64)) as *mut u32).write_unaligned(2820302411u32);
	v191 = (cx.fp as u64).wrapping_add(1448);
	(((v191 as u64)) as *mut u32).write_unaligned(3259730800u32);
	v193 = (cx.fp as u64).wrapping_add(1452);
	(((v193 as u64)) as *mut u32).write_unaligned(3345764771u32);
	v195 = (cx.fp as u64).wrapping_add(1456);
	(((v195 as u64)) as *mut u32).write_unaligned(3516065817u32);
	v197 = (cx.fp as u64).wrapping_add(1460);
	(((v197 as u64)) as *mut u32).write_unaligned(3600352804u32);
	v199 = (cx.fp as u64).wrapping_add(1464);
	(((v199 as u64)) as *mut u32).write_unaligned(4094571909u32);
	v201 = (cx.fp as u64).wrapping_add(1468);
	(((v201 as u64)) as *mut u32).write_unaligned(275423344u32);
	v203 = (cx.fp as u64).wrapping_add(1472);
	(((v203 as u64)) as *mut u32).write_unaligned(430227734u32);
	v205 = (cx.fp as u64).wrapping_add(1476);
	(((v205 as u64)) as *mut u32).write_unaligned(506948616u32);
	v207 = (cx.fp as u64).wrapping_add(1480);
	(((v207 as u64)) as *mut u32).write_unaligned(659060556u32);
	v209 = (cx.fp as u64).wrapping_add(1484);
	(((v209 as u64)) as *mut u32).write_unaligned(883997877u32);
	v211 = (cx.fp as u64).wrapping_add(1488);
	(((v211 as u64)) as *mut u32).write_unaligned(958139571u32);
	v213 = (cx.fp as u64).wrapping_add(1492);
	(((v213 as u64)) as *mut u32).write_unaligned(1322822218u32);
	v215 = (cx.fp as u64).wrapping_add(1496);
	(((v215 as u64)) as *mut u32).write_unaligned(1537002063u32);
	v217 = (cx.fp as u64).wrapping_add(1500);
	(((v217 as u64)) as *mut u32).write_unaligned(1747873779u32);
	v219 = (cx.fp as u64).wrapping_add(1504);
	(((v219 as u64)) as *mut u32).write_unaligned(1955562222u32);
	v221 = (cx.fp as u64).wrapping_add(1508);
	(((v221 as u64)) as *mut u32).write_unaligned(2024104815u32);
	v223 = (cx.fp as u64).wrapping_add(1512);
	(((v223 as u64)) as *mut u32).write_unaligned(2227730452u32);
	v225 = (cx.fp as u64).wrapping_add(1516);
	(((v225 as u64)) as *mut u32).write_unaligned(2361852424u32);
	v227 = (cx.fp as u64).wrapping_add(1520);
	(((v227 as u64)) as *mut u32).write_unaligned(2428436474u32);
	v229 = (cx.fp as u64).wrapping_add(1524);
	(((v229 as u64)) as *mut u32).write_unaligned(2756734187u32);
	v231 = (cx.fp as u64).wrapping_add(1528);
	(((v231 as u64)) as *mut u32).write_unaligned(3204031479u32);
	v233 = (cx.fp as u64).wrapping_add(1532);
	(((v233 as u64)) as *mut u32).write_unaligned(3329325298u32);
	(v236, v237) = (0u32, splat(v82 as u32));
	'l1: loop {
		'b5: {
			v238 = any(&v11);
			if v238 {
				(v249, v250, v251) = (0u32, v237, splat(0u32 as u32));
				'l4: loop {
					v252 = 64u32.wrapping_mul(a4);
					v255 = v252.wrapping_add(4u32.wrapping_mul(v236)).wrapping_add(v249);
					v257 = clt_r(splat(v255 as u32), a3);
					v258 = and_r(v11, v257);
					v259 = bic_r(v11, v257);
					v263 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v255 as u32)), R([vdupq_n_u32(0); 1]))), v258);
					v265 = bsl_r(v258, v263, v250);
					v267 = ceq_r(splat(v255 as u32), a3);
					v268 = and_r(v259, v267);
					v269 = bic_r(v259, v267);
					v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(128u32 as u32), v265));
					v273 = orr_r(R(core::array::from_fn(|r| vshlq_u32(v251.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))), v271);
					if v238 {
						v285 = v249.wrapping_add(1u32);
						if v238 {
							if ((v285 < 4u32)) {
								(v249, v250, v251) = (v285, v271, v273);
								continue 'l4;
							} else {
								(v275, v276) = (v273, v271);
								break 'b5;
							}
						} else {
							(v275, v276) = (v273, v271);
							break 'b5;
						}
					} else {
						(v275, v276) = (v273, v271);
						break 'b5;
					}
				}
			} else {
				(v275, v276) = (splat(0u32 as u32), v237);
				break 'b5;
			}
		}
		'b14: {
			v277 = fla((cx.fp as u64).wrapping_add(9472), 256);
			v279 = ((v236 as u64)).wrapping_mul(4u64);
			{ let i = words1(iota(0)); stj_u32(v11, v275, |j| (((cx.fp as u64).wrapping_add(9472).wrapping_add((v279 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			if v238 {
				v293 = v236.wrapping_add(1u32);
				if v238 {
					if ((v293 < 16u32)) {
						(v236, v237) = (v293, v276);
						continue 'l1;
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
		'b21: {
			v242 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
			v245 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v242);
			v246 = and_r(v11, v245);
			v247 = any(&v246);
			if v247 {
				v301 = fla((cx.fp as u64).wrapping_add(9528), 256);
				{ let i = words1(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64).wrapping_add(9528)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v304 = fla((cx.fp as u64).wrapping_add(9532), 256);
				{ let i = words1(iota(0)); stj_u32(v246, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64).wrapping_add(9532)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				v309 = 16u32;
				break 'b21;
			} else {
				v309 = 16u32;
				break 'b21;
			}
		}
		'l21: loop {
			'b26: {
				v312 = ((v309.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
				v313 = add64(v277, splat64(v312 as u64));
				v314 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v315 = R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
				v317 = orr_r(v315, R(core::array::from_fn(|r| vshlq_u32(v314.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
				v318 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v319 = R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
				v322 = eor_r(v317, orr_r(v319, R(core::array::from_fn(|r| vshlq_u32(v318.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
				v323 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v312 as u64))) as *const u8, iota(0), 256);
				v325 = eor_r(v322, R(core::array::from_fn(|r| vshlq_u32(v323.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
				v328 = ((v309.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
				v329 = add64(v277, splat64(v328 as u64));
				v330 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v331 = R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
				v333 = orr_r(v331, R(core::array::from_fn(|r| vshlq_u32(v330.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
				v334 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v335 = R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
				v338 = eor_r(v333, orr_r(v335, R(core::array::from_fn(|r| vshlq_u32(v334.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
				v339 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v328 as u64))) as *const u8, iota(0), 256);
				v341 = eor_r(v338, R(core::array::from_fn(|r| vshlq_u32(v339.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
				v343 = ((v309 as u64)).wrapping_mul(4u64);
				v344 = add64(v277, splat64(v343 as u64));
				v347 = ((v309.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
				v349 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v347 as u64))) as *const u8, iota(0), 256);
				v350 = add_r(v349, v325);
				v353 = ((v309.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
				v355 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v353 as u64))) as *const u8, iota(0), 256);
				{ let i = words1(iota(0)); stj_u32(v11, add_r(add_r(v350, v355), v341), |j| (((cx.fp as u64).wrapping_add(9472).wrapping_add((v343 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				if v238 {
					v377 = v309.wrapping_add(1u32);
					if v238 {
						if ((v377 < 64u32)) {
							v309 = v377;
							continue 'l21;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					break 'b26;
				}
			}
			v360 = add64(a0, splat64(0u64 as u64));
			v361 = lda_u32(v360, v11);
			v362 = add64(a0, splat64(4u64 as u64));
			v363 = lda_u32(v362, v11);
			v364 = add64(a0, splat64(8u64 as u64));
			v365 = lda_u32(v364, v11);
			v366 = add64(a0, splat64(12u64 as u64));
			v367 = lda_u32(v366, v11);
			v368 = add64(a0, splat64(16u64 as u64));
			v369 = lda_u32(v368, v11);
			v370 = add64(a0, splat64(20u64 as u64));
			v371 = lda_u32(v370, v11);
			v372 = add64(a0, splat64(24u64 as u64));
			v373 = lda_u32(v372, v11);
			v374 = add64(a0, splat64(28u64 as u64));
			v375 = lda_u32(v374, v11);
			(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v369, v371, v373, v375, 0u32, v361, v363, v365, v367);
			'l29: loop {
				'b34: {
					v394 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32)))));
					v396 = orr_r(v394, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))))));
					v397 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32)))));
					v400 = eor_r(v396, orr_r(v397, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32)))))));
					v401 = R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
					v404 = eor_r(v400, orr_r(v401, R(core::array::from_fn(|r| vshlq_u32(v385.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32)))))));
					v405 = and_r(v385, v386);
					v408 = eor_r(v405, and_r(mvn_r(v385), v387));
					v410 = add_r(add_r(v388, v404), v408);
					v412 = ((v389 as u64)).wrapping_mul(4u64);
					v414 = (((v106.wrapping_add(v412) as u64)) as *const u32).read_unaligned();
					v415 = add_r(v410, splat(v414 as u32));
					v417 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add((v412 as u64))) as *const u8, iota(0), 256);
					v418 = add_r(v415, v417);
					v419 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32)))));
					v421 = orr_r(v419, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))))));
					v422 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32)))));
					v425 = eor_r(v421, orr_r(v422, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32)))))));
					v426 = R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32)))));
					v429 = eor_r(v425, orr_r(v426, R(core::array::from_fn(|r| vshlq_u32(v390.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32)))))));
					v430 = and_r(v390, v391);
					v432 = eor_r(v430, and_r(v390, v392));
					v434 = eor_r(v432, and_r(v391, v392));
					v435 = add_r(v393, v418);
					v437 = add_r(add_r(v418, v429), v434);
					if v238 {
						v464 = v389.wrapping_add(1u32);
						if v238 {
							if ((v464 < 64u32)) {
								(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v435, v385, v386, v387, v464, v437, v390, v391, v392);
								continue 'l29;
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
				v439 = lda_u32(v360, v11);
				sta_u32(v360, v11, add_r(v439, v437));
				v442 = lda_u32(v362, v11);
				sta_u32(v362, v11, add_r(v442, v390));
				v445 = lda_u32(v364, v11);
				sta_u32(v364, v11, add_r(v445, v391));
				v448 = lda_u32(v366, v11);
				sta_u32(v366, v11, add_r(v448, v392));
				v451 = lda_u32(v368, v11);
				sta_u32(v368, v11, add_r(v451, v435));
				v454 = lda_u32(v370, v11);
				sta_u32(v370, v11, add_r(v454, v385));
				v457 = lda_u32(v372, v11);
				sta_u32(v372, v11, add_r(v457, v386));
				v460 = lda_u32(v374, v11);
				sta_u32(v374, v11, add_r(v460, v387));
				return ;
			}
		}
	}
}

