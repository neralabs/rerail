//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i466f423859a31aaa(cx: Cx) {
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
	ia5fca88faab9db9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `i128_max`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i467dd32f83b83a68(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v10;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v8;
			break 'b11;
		} else {
			v27 = v6;
			break 'b11;
		}
	}
	v28 = (cx.fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (cx.fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (cx.fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `sk_group_emit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46d42459003e5c25(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v9: R<1>;
	let mut v17: u32;
	let mut v25: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v123: u64;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v107: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v142: R<1>;
	let mut v153: bool;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v155: R<1>;
	let mut v174: R<1>;
	let mut v165: R<1>;
	let mut v156: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v169: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v190: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v344: u64;
	let mut v345: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v347: bool;
	let mut v208: u32;
	let mut v211: bool;
	let mut v353: bool;
	let mut v545: u64;
	let mut v549: u64;
	let mut v547: u64;
	let mut v215: u64;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v238: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v355: R<1>;
	let mut v225: u64;
	let mut v228: u64;
	let mut v230: i64;
	let mut v232: i64;
	let mut v233: i64;
	let mut v236: u64;
	let mut v364: u64;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v356: u32;
	let mut v553: u32;
	let mut v246: u32;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v386: R<1>;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v242: u32;
	let mut v243: u64;
	let mut v248: i64;
	let mut v249: u64;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v559: bool;
	let mut v244: u32;
	let mut v268: u32;
	let mut v302: R<1>;
	let mut v397: R<1>;
	let mut v399: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v561: R<1>;
	let mut v256: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v270: R<1>;
	let mut v305: R<1>;
	let mut v341: R<1>;
	let mut v402: u64;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v562: u32;
	let mut v266: u32;
	let mut v285: u32;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v277: u64;
	let mut v310: u64;
	let mut v313: u64;
	let mut v315: i64;
	let mut v317: i64;
	let mut v318: i64;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v325: i64;
	let mut v327: R<1>;
	let mut v407: u32;
	let mut v410: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v333: u32;
	let mut v415: u64;
	let mut v423: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: u64;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v604: i64;
	let mut v606: i64;
	let mut v607: i64;
	let mut v611: R<1>;
	let mut v600: u64;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v470: bool;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v616: u32;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v472: R<1>;
	let mut v517: R<1>;
	let mut v622: u64;
	let mut v631: i64;
	let mut v633: i64;
	let mut v634: i64;
	let mut v637: u64;
	let mut v641: u32;
	let mut v484: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v493: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v647: u32;
	let mut v648: u64;
	let mut v644: u32;
	let mut v645: R<1>;
	let mut v488: R<2>;
	let mut v494: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v530: R<1>;
	let mut v649: u32;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v496: R<1>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v653: u64;
	let mut v508: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v537: u32;
	let mut v512: R<2>;
	'b4: {
		v9 = k;
		v17 = 0u32;
		v25 = 0u64;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i1e907207c98d5119(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 1])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words1(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
		} else {
			break 'b20;
		}
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111, v112, v113) = (0u32, splat64(v25 as u64), splat(v17 as u32), splat(v84 as u32));
	'l23: loop {
		'b30: {
			v114 = add_r(splat(v110 as u32), a3);
			v115 = clt_r(v114, splat(256u32 as u32));
			v116 = v115;
			v117 = and_r(v9, v116);
			v118 = bic_r(v9, v116);
			v119 = any(&v117);
			if v119 {
				v123 = a0.wrapping_add(336u64);
				v127 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v117, v114), 4);
				v128 = sx64(v127);
				v129 = shl64(v128, ((1i64 as i64) as u32) % 64);
				v133 = bsl_w(v117, eor_r(v129, sar64(v128, ((63i64 as i64) as u32) % 64)), v111);
				v136 = v133;
				break 'b30;
			} else {
				v136 = v111;
				break 'b30;
			}
		}
		'b34: {
			v137 = bsl_w(v118, splat64(0u64 as u64), v136);
			v138 = fla((cx.fp as u64).wrapping_add(2816), 8);
			if v119 {
				(v150, v151, v152) = (v117, v137, splat(1u32 as u32));
				'l33: loop {
					'b41: {
						v153 = any(&v150);
						if v153 {
							v159 = ge64(v151, splat64(128u64 as u64));
							v160 = and_r(v150, v159);
							v161 = any(&v160);
							if v161 {
								v165 = bsl_r(v160, add_r(v152, splat(1u32 as u32)), v152);
								if v161 {
									v169 = bsl_w(v160, shr64(v151, (7u64 as u32) % 64), v151);
									(v150, v151, v152) = (v160, v169, v165);
									continue 'l33;
								} else {
									v155 = v165;
									break 'b41;
								}
							} else {
								v155 = v152;
								break 'b41;
							}
						} else {
							v155 = v152;
							break 'b41;
						}
					}
					v156 = bsl_r(v117, v155, v112);
					v142 = v156;
					break 'b34;
				}
			} else {
				v142 = v112;
				break 'b34;
			}
		}
		'b42: {
			v143 = bsl_r(v118, splat(0u32 as u32), v142);
			v144 = fla((cx.fp as u64).wrapping_add(3072), 8);
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v143, a3, a4, a5);
			v146 = fla((cx.fp as u64).wrapping_add(7680), 8);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v174 = v115;
				break 'b42;
			} else {
				v174 = splat(if v48 { u32::MAX } else { 0 });
				break 'b42;
			}
		}
		'b47: {
			v175 = v174;
			v176 = and_r(v9, v175);
			v177 = any(&v176);
			if v177 {
				v179 = add_r(splat(a2 as u32), v113);
				v180 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v182 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v176, a1, add_r(v179, v180), v137);
				break 'b47;
			} else {
				break 'b47;
			}
		}
		'b52: {
			v185 = fla((cx.fp as u64).wrapping_add(2820), 8);
			v186 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v187 = add_r(v113, v186);
			v188 = any(&v9);
			if v188 {
				v190 = v110.wrapping_add(a4);
				if v188 {
					if ((v190 < 256u32)) {
						(v110, v111, v112, v113) = (v190, v137, v143, v187);
						continue 'l23;
					} else {
						break 'b52;
					}
				} else {
					break 'b52;
				}
			} else {
				break 'b52;
			}
		}
		'b127: {
			if ((v37 == 0u32)) {
				'b62: {
					v199 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v200 = (v199 as u32);
					v201 = (v200 as u64);
					if ((v201 >= 128u64)) {
						(v206, v207) = (1u32, v201);
						'l61: loop {
							v208 = v206.wrapping_add(1u32);
							if v188 {
								v215 = v207.wrapping_shr(7u64 as u32);
								if v188 {
									if ((v215 >= 128u64)) {
										(v206, v207) = (v208, v215);
										continue 'l61;
									} else {
										v210 = v208;
										break 'b62;
									}
								} else {
									v210 = v208;
									break 'b62;
								}
							} else {
								v210 = v208;
								break 'b62;
							}
						}
					} else {
						v210 = 1u32;
						break 'b62;
					}
				}
				'b76: {
					v211 = (0u32 < v200);
					if v211 {
						(v223, v224) = (0u32, splat(v210 as u32));
						'l75: loop {
							'b95: {
								v225 = a0.wrapping_add(1360u64);
								v228 = v225.wrapping_add((((v223 as u64)).wrapping_mul(16u64)));
								v230 = (((v228.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v232 = (((v230 as u64)) as i64);
								v233 = v232.wrapping_shl((1i64 as i64) as u32);
								v236 = (((v233 ^ v232.wrapping_shr((63i64 as i64) as u32))) as u64);
								if v188 {
									if ((v236 >= 128u64)) {
										(v242, v243) = (1u32, v236);
										'l99: loop {
											v244 = v242.wrapping_add(1u32);
											if v188 {
												v256 = v243.wrapping_shr(7u64 as u32);
												if v188 {
													if ((v256 >= 128u64)) {
														(v242, v243) = (v244, v256);
														continue 'l99;
													} else {
														v246 = v244;
														break 'b95;
													}
												} else {
													v246 = v244;
													break 'b95;
												}
											} else {
												v246 = v244;
												break 'b95;
											}
										}
									} else {
										v246 = 1u32;
										break 'b95;
									}
								} else {
									v246 = 1u32;
									break 'b95;
								}
							}
							'b112: {
								v248 = (((v228.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v249 = (v248 as u64);
								if v188 {
									if ((v249 >= 128u64)) {
										(v264, v265) = (1u32, v249);
										'l122: loop {
											v266 = v264.wrapping_add(1u32);
											if v188 {
												v277 = v265.wrapping_shr(7u64 as u32);
												if v188 {
													if ((v277 >= 128u64)) {
														(v264, v265) = (v266, v277);
														continue 'l122;
													} else {
														v268 = v266;
														break 'b112;
													}
												} else {
													v268 = v266;
													break 'b112;
												}
											} else {
												v268 = v266;
												break 'b112;
											}
										}
									} else {
										v268 = 1u32;
										break 'b112;
									}
								} else {
									v268 = 1u32;
									break 'b112;
								}
							}
							v270 = add_r(v224, splat(v246.wrapping_add(v268) as u32));
							if v188 {
								v285 = v223.wrapping_add(1u32);
								if v188 {
									if ((v285 < v200)) {
										(v223, v224) = (v285, v270);
										continue 'l75;
									} else {
										v238 = v270;
										break 'b76;
									}
								} else {
									v238 = v270;
									break 'b76;
								}
							} else {
								v238 = v270;
								break 'b76;
							}
						}
					} else {
						v238 = splat(v210 as u32);
						break 'b76;
					}
				}
				'b96: {
					if v48 {
						v293 = ceq_r(a3, splat(0u32 as u32));
						v296 = v293;
						break 'b96;
					} else {
						v296 = splat(if v48 { u32::MAX } else { 0 });
						break 'b96;
					}
				}
				'b115: {
					v297 = v296;
					v298 = and_r(v9, v297);
					v299 = any(&v298);
					if v299 {
						v302 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, add_r(splat(a2 as u32), v187), v201);
						if v299 {
							if v211 {
								(v307, v308, v309) = (v302, 0u32, splat64(v25 as u64));
								'l140: loop {
									v310 = a0.wrapping_add(1360u64);
									v313 = v310.wrapping_add((((v308 as u64)).wrapping_mul(16u64)));
									v315 = (((v313.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v317 = (((v315 as u64)) as i64);
									v318 = v317.wrapping_shl((1i64 as i64) as u32);
									v322 = bsl_w(v298, splat64(((((v318 ^ v317.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64), v309);
									v323 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, v307, v322);
									v325 = (((v313.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v327 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, v323, ((v325 as u64)));
									if v299 {
										v333 = v308.wrapping_add(1u32);
										if v299 {
											if ((v333 < v200)) {
												(v307, v308, v309) = (v327, v333, v322);
												continue 'l140;
											} else {
												break 'b115;
											}
										} else {
											break 'b115;
										}
									} else {
										break 'b115;
									}
								}
							} else {
								break 'b115;
							}
						} else {
							break 'b115;
						}
					} else {
						break 'b115;
					}
				}
				v305 = add_r(v187, v238);
				v341 = v305;
				break 'b127;
			} else {
				if ((v37 == 2u32)) {
					v344 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v345 = (v344 as u32);
					(v349, v350, v351, v352) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l63: loop {
						'b79: {
							v353 = any(&v349);
							if v353 {
								v359 = clt_r(v350, splat(v345 as u32));
								v360 = and_r(v349, v359);
								v361 = any(&v360);
								if v361 {
									v364 = a0.wrapping_add(18768u64);
									v367 = add64(splat64(v364 as u64), mul64(cat_w(v350, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v369 = ld_u64((0u64.wrapping_add((v364 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v360, v350), 16);
									v370 = ne64(v369, splat64((-1i64 as i64) as u64));
									v371 = v370;
									v372 = and_r(v360, v371);
									v374 = ld_u64(base_on(&v372, 0u64.wrapping_add((v364 as u64)).wrapping_add(8u64)), ix_on(v372, v350), 16);
									v377 = and_r(v370, lt64s(splat64((0i64 as i64) as u64), v374));
									v378 = and_r(v360, v377);
									v379 = bic_r(v360, v377);
									v381 = bsl_r(v379, splat(0u32 as u32), bsl_r(v378, splat(1u32 as u32), v351));
									v383 = bsl_r(v360, add_r(v352, v381), v352);
									if v361 {
										v386 = add_r(v350, splat(a4 as u32));
										(v349, v350, v351, v352) = (v360, v386, v381, v383);
										continue 'l63;
									} else {
										v355 = v383;
										break 'b79;
									}
								} else {
									v355 = v352;
									break 'b79;
								}
							} else {
								v355 = v352;
								break 'b79;
							}
						}
						'b97: {
							v356 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v355, a3, a4, a5);
							if v48 {
								v389 = ceq_r(a3, splat(0u32 as u32));
								v392 = v389;
								break 'b97;
							} else {
								v392 = splat(if v48 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b116: {
							v393 = v392;
							v394 = and_r(v9, v393);
							v395 = any(&v394);
							if v395 {
								v397 = add_r(splat(a2 as u32), v187);
								v399 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v394, a1, v397, ((v356 as u64)));
								break 'b116;
							} else {
								break 'b116;
							}
						}
						'b142: {
							v402 = (v356 as u64);
							if ((v402 >= 128u64)) {
								(v405, v406) = (1u32, v402);
								'l141: loop {
									v407 = v405.wrapping_add(1u32);
									if v188 {
										v415 = v406.wrapping_shr(7u64 as u32);
										if v188 {
											if ((v415 >= 128u64)) {
												(v405, v406) = (v407, v415);
												continue 'l141;
											} else {
												v409 = v407;
												break 'b142;
											}
										} else {
											v409 = v407;
											break 'b142;
										}
									} else {
										v409 = v407;
										break 'b142;
									}
								}
							} else {
								v409 = 1u32;
								break 'b142;
							}
						}
						v410 = add_r(v187, splat(v409 as u32));
						if ((0u32 < v345)) {
							(v423, v424, v425, v426, v427) = (0u32, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), v410);
							'l162: loop {
								'b175: {
									v428 = add_r(splat(v423 as u32), a3);
									v429 = clt_r(v428, splat(v345 as u32));
									v430 = v429;
									v431 = and_r(v9, v430);
									v432 = a0.wrapping_add(18768u64);
									v435 = add64(splat64(v432 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v436 = add64(v435, splat64(0u64 as u64));
									v437 = ld_u64(base_on(&v431, 0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)), ix_on(v431, v428), 16);
									v439 = and_r(v429, ne64(v437, splat64((-1i64 as i64) as u64)));
									v440 = v439;
									v441 = and_r(v9, v440);
									v442 = add64(v435, splat64(8u64 as u64));
									v443 = ld_u64(base_on(&v441, 0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)), ix_on(v441, v428), 16);
									v445 = and_r(v439, lt64s(splat64((0i64 as i64) as u64), v443));
									v446 = fla((cx.fp as u64).wrapping_add(3328), 8);
									v447 = v445;
									v448 = and_r(v9, v447);
									v449 = bic_r(v9, v447);
									v450 = any(&v448);
									if v450 {
										v454 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v448, v428), 16);
										v455 = v454;
										(v467, v468, v469) = (v448, v455, splat(1u32 as u32));
										'l174: loop {
											'b188: {
												v470 = any(&v467);
												if v470 {
													v478 = ge64(v468, splat64(128u64 as u64));
													v479 = and_r(v467, v478);
													v480 = any(&v479);
													if v480 {
														v484 = bsl_r(v479, add_r(v469, splat(1u32 as u32)), v469);
														if v480 {
															v488 = bsl_w(v479, shr64(v468, (7u64 as u32) % 64), v468);
															(v467, v468, v469) = (v479, v488, v484);
															continue 'l174;
														} else {
															v472 = v484;
															break 'b188;
														}
													} else {
														v472 = v469;
														break 'b188;
													}
												} else {
													v472 = v469;
													break 'b188;
												}
											}
											v473 = bsl_r(v448, v472, v424);
											v474 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v448, v428), 16);
											v475 = v474;
											(v491, v492, v493) = (v448, v475, splat(1u32 as u32));
											'l197: loop {
												'b210: {
													v494 = any(&v491);
													if v494 {
														v502 = ge64(v492, splat64(128u64 as u64));
														v503 = and_r(v491, v502);
														v504 = any(&v503);
														if v504 {
															v508 = bsl_r(v503, add_r(v493, splat(1u32 as u32)), v493);
															if v504 {
																v512 = bsl_w(v503, shr64(v492, (7u64 as u32) % 64), v492);
																(v491, v492, v493) = (v503, v512, v508);
																continue 'l197;
															} else {
																v496 = v508;
																break 'b210;
															}
														} else {
															v496 = v493;
															break 'b210;
														}
													} else {
														v496 = v493;
														break 'b210;
													}
												}
												v497 = bsl_r(v448, v496, v425);
												v499 = bsl_r(v448, add_r(v473, v497), v426);
												(v458, v459, v460) = (v499, v473, v497);
												break 'b175;
											}
										}
									} else {
										(v458, v459, v460) = (v426, v424, v425);
										break 'b175;
									}
								}
								'b189: {
									v461 = bsl_r(v449, splat(0u32 as u32), v458);
									v462 = fla((cx.fp as u64).wrapping_add(3584), 8);
									ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v461, a3, a4, a5);
									cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v517 = v445;
										break 'b189;
									} else {
										v517 = splat(if v48 { u32::MAX } else { 0 });
										break 'b189;
									}
								}
								'b205: {
									v518 = v517;
									v519 = and_r(v9, v518);
									v520 = any(&v519);
									if v520 {
										v522 = add_r(splat(a2 as u32), v427);
										v523 = ld_u32(((cx.fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v524 = add_r(v522, v523);
										v525 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v519, v428), 16);
										v527 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v519, a1, v524, v525);
										v528 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v519, v428), 16);
										v530 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v519, a1, v527, v528);
										break 'b205;
									} else {
										break 'b205;
									}
								}
								v533 = fla((cx.fp as u64).wrapping_add(3332), 8);
								v534 = ld_u32(((cx.fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v535 = add_r(v427, v534);
								if v188 {
									v537 = v423.wrapping_add(a4);
									if v188 {
										if ((v537 < v345)) {
											(v423, v424, v425, v426, v427) = (v537, v459, v460, v461, v535);
											continue 'l162;
										} else {
											v341 = v535;
											break 'b127;
										}
									} else {
										v341 = v535;
										break 'b127;
									}
								} else {
									v341 = v535;
									break 'b127;
								}
							}
						} else {
							v341 = v410;
							break 'b127;
						}
					}
				} else {
					'b72: {
						v347 = (v37 == 1u32);
						if v347 {
							v545 = a0.wrapping_add(2384u64);
							v549 = v545;
							break 'b72;
						} else {
							v547 = a0.wrapping_add(51536u64);
							v549 = v547;
							break 'b72;
						}
					}
					'b92: {
						if v347 {
							v553 = 4096u32;
							break 'b92;
						} else {
							v553 = 8192u32;
							break 'b92;
						}
					}
					(v555, v556, v557, v558) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l98: loop {
						'b119: {
							v559 = any(&v555);
							if v559 {
								v565 = clt_r(v556, splat(v553 as u32));
								v566 = and_r(v555, v565);
								v567 = any(&v566);
								if v567 {
									v573 = ld_u32((0u64.wrapping_add((v549 as u64))) as *const u8, ix_on(v566, v556), 4);
									v575 = cne_r(v573, splat(0u32 as u32));
									v576 = and_r(v566, v575);
									v577 = bic_r(v566, v575);
									v579 = bsl_r(v577, splat(0u32 as u32), bsl_r(v576, splat(1u32 as u32), v557));
									v581 = bsl_r(v566, add_r(v558, v579), v558);
									if v567 {
										v584 = add_r(v556, splat(a4 as u32));
										(v555, v556, v557, v558) = (v566, v584, v579, v581);
										continue 'l98;
									} else {
										v561 = v581;
										break 'b119;
									}
								} else {
									v561 = v558;
									break 'b119;
								}
							} else {
								v561 = v558;
								break 'b119;
							}
						}
						'b143: {
							v562 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v561, a3, a4, a5);
							if v48 {
								v587 = ceq_r(a3, splat(0u32 as u32));
								v590 = v587;
								break 'b143;
							} else {
								v590 = splat(if v48 { u32::MAX } else { 0 });
								break 'b143;
							}
						}
						'b165: {
							v591 = v590;
							v592 = and_r(v9, v591);
							v593 = any(&v592);
							if v593 {
								v595 = add_r(splat(a2 as u32), v187);
								v597 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v592, a1, v595, ((v562 as u64)));
								if v347 {
									v604 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v606 = (((v604 as u64)) as i64);
									v607 = v606.wrapping_shl((1i64 as i64) as u32);
									v611 = id77644679607af03(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v592, a1, v597, ((((v607 ^ v606.wrapping_shr((63i64 as i64) as u32))) as u64)));
									break 'b165;
								} else {
									break 'b165;
								}
							} else {
								break 'b165;
							}
						}
						'b177: {
							v600 = (v562 as u64);
							if ((v600 >= 128u64)) {
								(v614, v615) = (1u32, v600);
								'l176: loop {
									v616 = v614.wrapping_add(1u32);
									if v188 {
										v622 = v615.wrapping_shr(7u64 as u32);
										if v188 {
											if ((v622 >= 128u64)) {
												(v614, v615) = (v616, v622);
												continue 'l176;
											} else {
												v618 = v616;
												break 'b177;
											}
										} else {
											v618 = v616;
											break 'b177;
										}
									} else {
										v618 = v616;
										break 'b177;
									}
								}
							} else {
								v618 = 1u32;
								break 'b177;
							}
						}
						'b194: {
							if v347 {
								v631 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v633 = (((v631 as u64)) as i64);
								v634 = v633.wrapping_shl((1i64 as i64) as u32);
								v637 = (((v634 ^ v633.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v637 >= 128u64)) {
									(v647, v648) = (1u32, v637);
									'l202: loop {
										v649 = v647.wrapping_add(1u32);
										if v188 {
											v653 = v648.wrapping_shr(7u64 as u32);
											if v188 {
												if ((v653 >= 128u64)) {
													(v647, v648) = (v649, v653);
													continue 'l202;
												} else {
													v641 = v649;
													break 'b194;
												}
											} else {
												v641 = v649;
												break 'b194;
											}
										} else {
											v641 = v649;
											break 'b194;
										}
									}
								} else {
									v641 = 1u32;
									break 'b194;
								}
							} else {
								v641 = 0u32;
								break 'b194;
							}
						}
						v644 = (words1(add_r(v187, splat(v618.wrapping_add(v641) as u32)))[first(&v9) & 7] as u32);
						v645 = ib5bb4cd7d2e072d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v549, v553, a1, a2, v644, a3, a4, a5);
						v341 = v645;
						break 'b127;
					}
				}
			}
		}
		return v341;
	}
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46d6dc15e027cbb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	'b3: {
		v1 = k;
		v21 = add64(a6, splat64(324u64 as u64));
		v22 = lda_u32(v21, v1);
		v29 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v22, a8), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i9947d3c1e8b459b8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a1, a4, a6, a8, a9);
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = lda_u32(v21, v44);
			v54 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v47, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v44);
			v55 = i0f7e21ef9d62801b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, v54, splat(a9 as u32));
			v56 = id486f558c0d7cbe1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a1, a4, a6, a8, a9, a10);
			v57 = i8b7dcc1f8f86c605(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v44, a0, a1, a2, a3, a4, a5, a6, a7, a8, v55, v56, a9, a10);
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v67 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v60);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i471948c6deeed6d1(cx: Cx) {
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
	iff893c2281184e95(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i472e3da6c54709c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32) -> R<1> {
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
	v20 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, a0, v19, a3);
	v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v20), 1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i473bcbace9c9f4c3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
}

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i477caad3924b37a5(cx: Cx) {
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
	i949d3706d05a28ff(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47ab4dc1e778a202(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words1(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words1(v154)[first(&v58) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48104c4e96b69729(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, a3);
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4810f7e70311a7df(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v38: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v16 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v17 = mul_r(a4, v16);
		v18 = i3fe12d0a3eb21392(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
		v19 = add_r(v17, v18);
		if ((a3 == 0u32)) {
			v38 = v19;
			break 'b3;
		} else {
			v27 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v29 = sub_r(v27, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v31 = clt_r(v29, splat(1024u32 as u32));
			v32 = bic_r(v1, v31);
			v33 = bsl_r(v32, splat(1024u32 as u32), v29);
			v34 = i3fe12d0a3eb21392(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
			v36 = add_r(v19, mul_r(v33, v34));
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48475d84cd5bc42b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v71: R<1>;
	let mut v80: bool;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v82: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v149: bool;
	let mut v136: u32;
	let mut v185: R<2>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v151: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v164: R<1>;
	let mut v170: R<1>;
	let mut v176: R<1>;
	let mut v183: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v238: bool;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v228: u32;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v332: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	'b4: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v38 = lda_u64(add64(a0, splat64(216u64 as u64)), v4);
		v40 = lda_u32(add64(v38, splat64(360u64 as u64)), v4);
		v42 = ceq_r(v40, splat(0u32 as u32));
		v43 = and_r(v4, v42);
		v44 = bic_r(v4, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u64(add64(a0, splat64(224u64 as u64)), v44);
			v49 = add64(a0, splat64(208u64 as u64));
			v50 = fla((cx.fp as u64).wrapping_add(18944), 48);
			cpy(at((cx.fp as u64).wrapping_add(18944), iota(0), 48), l64(v49), &v44, 48);
			v52 = ld_u64(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 48);
			v53 = fla((cx.fp as u64).wrapping_add(18968), 48);
			v54 = ld_u32(((cx.fp as u64).wrapping_add(18968)) as *const u8, iota(0), 48);
			v59 = lda_u32(add64(v52, mul64(cat_w(add_r(v54, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v44);
			v60 = i16518c53672f6c45(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v44, a0, v59);
			v61 = add64(a0, splat64(176u64 as u64));
			v62 = lda_u64(v61, v44);
			v63 = i6ea7c462167a1809(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, v62, a1);
			v65 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v40));
			v68 = lda_u32(add64(v48, cat_w(v65, R([vdupq_n_u32(0); 1]))), v44);
			(v73, v74, v75, v76, v77, v78, v79) = (v44, 0u32, splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
			'l3: loop {
				'b9: {
					v80 = any(&v73);
					if v80 {
						v90 = clt_r(splat(v74 as u32), v68);
						v93 = and_r(v90, ceq_r(v75, splat(4294967295u32 as u32)));
						v94 = and_r(v73, v93);
						v95 = any(&v94);
						if v95 {
							'b14: {
								v98 = bsl_r(v94, v65, v76);
								v99 = add_r(v98, splat(4u32 as u32));
								v100 = 5u32.wrapping_mul(v74);
								v106 = lda_u32(add64(v48, cat_w(add_r(v99, splat(4u32.wrapping_mul(v100.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v94);
								v107 = bsl_r(v94, v106, v77);
								v108 = ceq_r(v107, a2);
								v109 = v108;
								v110 = and_r(v94, v109);
								v111 = any(&v110);
								if v111 {
									v114 = bsl_r(v110, v65, v78);
									v115 = add_r(v114, splat(4u32 as u32));
									v121 = lda_u32(add64(v48, cat_w(add_r(v115, splat(4u32.wrapping_mul(v100.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v110);
									v122 = bsl_r(v110, v121, v79);
									v124 = bsl_r(v110, ceq_r(v122, v63), v108);
									(v127, v128, v129) = (v124, v114, v122);
									break 'b14;
								} else {
									(v127, v128, v129) = (v108, v78, v79);
									break 'b14;
								}
							}
							v130 = v127;
							v131 = and_r(v94, v130);
							v132 = bsl_r(v131, splat(v74 as u32), v75);
							v133 = bic_r(v94, v43);
							v134 = any(&v133);
							if v134 {
								v136 = v74.wrapping_add(1u32);
								(v73, v74, v75, v76, v77, v78, v79) = (v133, v136, v132, v98, v107, v128, v129);
								continue 'l3;
							} else {
								v82 = v132;
								break 'b9;
							}
						} else {
							v82 = v75;
							break 'b9;
						}
					} else {
						v82 = v75;
						break 'b9;
					}
				}
				v84 = ceq_r(v82, splat(4294967295u32 as u32));
				v85 = and_r(v44, v84);
				v86 = orr_r(v43, v85);
				v87 = bic_r(v44, v86);
				v88 = any(&v87);
				if v88 {
					v141 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v144, v145, v146, v147, v148) = (v87, 0u32, splat(v13 as u32), v141, splat(v13 as u32));
					'l15: loop {
						'b22: {
							v149 = any(&v144);
							if v149 {
								v185 = lda_u64(v61, v144);
								v189 = lda_u32(add64(v185, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v144);
								v190 = bsl_r(v144, v189, v146);
								v192 = clt_r(splat(v145 as u32), v190);
								v193 = and_r(v144, v192);
								v194 = any(&v193);
								if v194 {
									'b26: {
										v200 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((v145 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v201 = and_r(v193, v200);
										v202 = any(&v201);
										if v202 {
											v209 = bsl_r(v201, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v145))) as u32)), v148);
											v210 = i59fc8e662b0250e4(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v201, a0, v209);
											v211 = v210;
											v215 = bsl_r(v201, mul_r(eor_r(v147, (lo::<1, 2>(v211))), splat(2246822519u32 as u32)), v147);
											v220 = bsl_r(v201, mul_r(eor_r(v215, (lo::<1, 2>(shr64(v211, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v147);
											(v223, v224) = (v220, v209);
											break 'b26;
										} else {
											(v223, v224) = (v147, v148);
											break 'b26;
										}
									}
									v225 = bic_r(v193, v86);
									v226 = any(&v225);
									if v226 {
										v228 = v145.wrapping_add(1u32);
										(v144, v145, v146, v147, v148) = (v225, v228, v190, v223, v224);
										continue 'l15;
									} else {
										v151 = v223;
										break 'b22;
									}
								} else {
									v151 = v147;
									break 'b22;
								}
							} else {
								v151 = v147;
								break 'b22;
							}
						}
						v153 = eor_r(v151, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v155 = lda_u32(add64(v60, splat64(344u64 as u64)), v87);
						v156 = sub_r(v155, splat(1u32 as u32));
						v157 = add_r(v65, splat(4u32 as u32));
						v158 = mul_r(splat(5u32 as u32), v82);
						v164 = lda_u32(add64(v48, cat_w(add_r(v157, mul_r(splat(4u32 as u32), add_r(v158, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v87);
						v170 = lda_u32(add64(v48, cat_w(add_r(v157, mul_r(splat(4u32 as u32), add_r(v158, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v87);
						v176 = lda_u32(add64(v48, cat_w(add_r(v157, mul_r(splat(4u32 as u32), add_r(v158, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v87);
						v183 = lda_u32(add64(v48, cat_w(add_r(v170, mul_r(splat(4u32 as u32), and_r(v153, sub_r(v176, splat(1u32 as u32))))), R([vdupq_n_u32(0); 1]))), v87);
						(v231, v232, v233, v234, v235, v236, v237) = (v87, v183, splat(v35 as u32), v86, splat(if v36 { u32::MAX } else { 0 }), a6, a6);
						'l25: loop {
							'b33: {
								v238 = any(&v231);
								if v238 {
									v247 = cne_r(v232, splat(0u32 as u32));
									v248 = and_r(v231, v247);
									v249 = any(&v248);
									if v249 {
										'b38: {
											v252 = sub_r(v232, splat(1u32 as u32));
											v254 = lda_u64(add64(v60, splat64(600u64 as u64)), v248);
											v255 = mul_r(splat(4u32 as u32), v252);
											v260 = lda_u32(add64(v60, add64(v254, cat_w(v255, R([vdupq_n_u32(0); 1])))), v248);
											v261 = bsl_r(v248, v260, v233);
											v263 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v261.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v264 = and_r(v248, v263);
											v265 = bic_r(v248, v264);
											v266 = bic_r(v265, v234);
											v267 = any(&v266);
											if v267 {
												'b39: {
													v270 = fla((cx.fp as u64).wrapping_add(13312), 48);
													cpy(at((cx.fp as u64).wrapping_add(13312), iota(0), 48), l64(v49), &v266, 48);
													v272 = fla((cx.fp as u64).wrapping_add(13356), 48);
													v273 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
													v274 = ceq_r(v273, splat(4u32 as u32));
													v275 = v274;
													v276 = and_r(v266, v275);
													v277 = fla((cx.fp as u64).wrapping_add(13348), 48);
													v278 = ld_u32(((cx.fp as u64).wrapping_add(13348)) as *const u8, iota(0), 48);
													v281 = bsl_r(v266, and_r(v274, ceq_r(v278, splat(1u32 as u32))), v235);
													v282 = v281;
													v283 = and_r(v266, v282);
													v284 = any(&v283);
													if v284 {
														v294 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v283, v60, v252, v156);
														v296 = lda_u32(add64(a0, splat64(248u64 as u64)), v283);
														v299 = bsl_r(v283, ge64s(v294, cat_w(v296, R([vdupq_n_u32(0); 1]))), v281);
														v302 = v299;
														break 'b39;
													} else {
														v302 = v281;
														break 'b39;
													}
												}
												v303 = v302;
												v304 = and_r(v266, v303);
												v305 = orr_r(v264, v304);
												v306 = bic_r(v266, v305);
												v307 = bic_r(v306, v234);
												v308 = any(&v307);
												if v308 {
													v310 = ia76d3606fae42e1c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v307, a0, a1, v60, v252);
													v312 = ceq_r(v310, R([vdupq_n_u32(0); 1]));
													v313 = and_r(v307, v312);
													v314 = orr_r(v305, v313);
													v315 = bic_r(v307, v314);
													v316 = bic_r(v315, v234);
													v317 = any(&v316);
													if v317 {
														v321 = i8764d5d924b14ab9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v316, a0, a1, orr_r(v252, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v236);
														v322 = bsl_r(v316, v321, v236);
														if a3 {
															v325 = bsl_r(v316, v321, v237);
															v326 = orr_r(v234, v316);
															(v287, v288, v289, v290) = (v326, v281, v322, v325);
															break 'b38;
														} else {
															(v287, v288, v289, v290) = (v234, v281, v322, v237);
															break 'b38;
														}
													} else {
														(v287, v288, v289, v290) = (v234, v281, v236, v237);
														break 'b38;
													}
												} else {
													(v287, v288, v289, v290) = (v234, v281, v236, v237);
													break 'b38;
												}
											} else {
												(v287, v288, v289, v290) = (v234, v235, v236, v237);
												break 'b38;
											}
										}
										v291 = bic_r(v248, v287);
										v292 = any(&v291);
										if v292 {
											v332 = lda_u32(add64(v48, cat_w(add_r(v164, v255), R([vdupq_n_u32(0); 1]))), v291);
											(v231, v232, v233, v234, v235, v236, v237) = (v291, v332, v261, v287, v288, v289, v290);
											continue 'l25;
										} else {
											(v240, v241, v242) = (v287, v289, v290);
											break 'b33;
										}
									} else {
										(v240, v241, v242) = (v234, v236, v237);
										break 'b33;
									}
								} else {
									(v240, v241, v242) = (v234, v236, v237);
									break 'b33;
								}
							}
							v243 = bic_r(v87, v240);
							v244 = bsl_r(v243, v241, v242);
							v71 = v244;
							break 'b4;
						}
					}
				} else {
					v71 = a6;
					break 'b4;
				}
			}
		} else {
			v71 = a6;
			break 'b4;
		}
	}
	return v71;
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4866de52cb2010a2(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u32;
	let mut v145: bool;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v157: R<1>;
	let mut v169: u32;
	let mut v173: R<1>;
	let mut v175: u32;
	let mut v178: i64;
	let mut v181: i32;
	let mut v185: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(200u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = i16518c53672f6c45(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<1, 2>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 1]))), v36);
				v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v94 = lda_u32(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 1]))), v86);
				v99 = bsl_r(v86, (lo::<1, 2>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 7] as u64);
			v109 = (words1(v67)[first(&v72) & 7] as u32);
			v110 = (words1(v69)[first(&v72) & 7] as u32);
			i100ab5ef4cb30618(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v142 = (l64(v68)[first(&v127) & 7] as u64);
						v143 = (words1(v67)[first(&v127) & 7] as u32);
						v144 = (words1(v69)[first(&v127) & 7] as u32);
						v145 = ie87f03966e46bdbc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v127, v31, v142, v143, v144, true);
						v146 = (!v145);
						if v146 {
							icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v127, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v157 = bsl_r(v127, splat(if v146 { u32::MAX } else { 0 }), v70);
					v149 = v157;
					break 'b19;
				} else {
					v149 = v70;
					break 'b19;
				}
			}
			v150 = v149;
			v151 = and_r(v123, v150);
			v152 = any(&v151);
			if v152 {
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v151, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((cx.fp as u64).wrapping_add(10240), 240);
		i6cd5d067f7cfb0d0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, a1);
		v134 = fla((cx.fp as u64).wrapping_add(35840), 240);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(35840), &v6, 240);
		i497fc6015f32bd7a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, v132, a3, a4, a5, a6);
		v137 = lda_u32(v32, v6);
		v138 = (words1(v137)[first(&v6) & 7] as u32);
		ie3ed36e13c18c1a6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, a0, v138, a1, v120, a3, a4, a5, a6);
		v140 = i46d42459003e5c25(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v162 = a7.wrapping_add(0u64);
			v163 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, a8, 1u32, v140, 8u32);
			(((v162 as u64)) as *mut u32).write_unaligned((words1(v163)[last(&v123)] as u32));
			break 'b25;
		} else {
			break 'b25;
		}
	}
	v169 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v169 == 4294967295u32)) {
		return ;
	} else {
		v173 = i46d42459003e5c25(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, a1, v169, a4, a5, a6);
		if v124 {
			v175 = v117.wrapping_add(216u32);
			v178 = (((v175 & ((!0u32)))) as i64);
			v181 = (((a1.wrapping_add(((v175 as u64))) as u64)) as *const i32).read_unaligned();
			v185 = (v178.wrapping_add((((v181 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			ie980564791373f69(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, a1, v185.wrapping_add(8u32.wrapping_mul(a3)), splat(v169 as u32), v140, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48c85e5f3216eb64(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = if7d95900dc4f3f64(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48d3091e30572c3d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: bool;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v54: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v62: bool;
	let mut v79: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v119: u32;
	let mut v111: R<1>;
	let mut v113: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v18 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43) = (0u32, v13, v7, false);
					'l9: loop {
						'b13: {
							v45 = 1200u32.wrapping_add(16u32.wrapping_mul(v40));
							v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = (v49 == 0u32);
							if v50 {
								v69 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b13;
							} else {
								v73 = v50;
								break 'b13;
							}
						}
						'b16: {
							if ((!v73)) {
								(v60, v61, v62) = (v42, v41, v43);
								break 'b16;
							} else {
								v79 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v84 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v79)) as u64))) as u64)) as *const u32).read_unaligned();
								v88 = (((a0.wrapping_add(((v84.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u32).read_unaligned();
								v96 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v91)) as u64))) as u64)) as *const u32).read_unaligned();
								v100 = (((a0.wrapping_add(((v96.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v88 != v100)) {
									(v60, v61, v62) = (v42, v41, v43);
									break 'b16;
								} else {
									v106 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
									v107 = (((v106 as u64)) as *const u32).read_unaligned();
									if ((((v107 & 2u32)) != 0u32)) {
										v111 = orr_r(v42, v2);
										(v60, v61, v62) = (v111, false, v43);
										break 'b16;
									} else {
										v113 = (((v106 as u64)) as *const u32).read_unaligned();
										if ((((v113 & 1u32)) != 0u32)) {
											(v60, v61, v62) = (v42, v41, true);
											break 'b16;
										} else {
											(v60, v61, v62) = (v42, v41, v43);
											break 'b16;
										}
									}
								}
							}
						}
						v63 = bic_r(v2, v60);
						v64 = any(&v63);
						if v64 {
							v119 = v40.wrapping_add(1u32);
							if v64 {
								if ((v119 < a1)) {
									(v40, v41, v42, v43) = (v119, v61, v60, v62);
									continue 'l9;
								} else {
									(v52, v53, v54) = (v60, v62, v61);
									break 'b10;
								}
							} else {
								(v52, v53, v54) = (v60, v62, v61);
								break 'b10;
							}
						} else {
							(v52, v53, v54) = (v60, v62, v61);
							break 'b10;
						}
					}
				} else {
					(v52, v53, v54) = (v7, false, v13);
					break 'b10;
				}
			}
			v55 = bic_r(v2, v52);
			v56 = if any(&v55) { v53 } else { v54 };
			v38 = v56;
			break 'b6;
		}
	}
	return v38;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48ef3712f3341d1e(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v1 = k;
		v8 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
		v9 = v8;
		v10 = and_r(v1, v9);
		v11 = bic_r(v1, v9);
		v13 = lda_u32(add64(a0, splat64(48u64 as u64)), v10);
		v15 = lda_u32(add64(a0, splat64(44u64 as u64)), v10);
		v16 = sub_r(v13, v15);
		v17 = any(&v11);
		if v17 {
			v19 = add64(a0, splat64(16u64 as u64));
			v20 = lda_u64(v19, v11);
			v21 = i9403162b5acd01c2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, v20);
			v22 = lda_u64(v19, v11);
			v24 = lda_u32(add64(v22, splat64(8u64 as u64)), v11);
			v26 = bsl_r(v11, sub_r(v21, v24), v16);
			v29 = v26;
			break 'b3;
		} else {
			v29 = v16;
			break 'b3;
		}
	}
	return v29;
}

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i492bb3c01a461f2e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<2>, a4: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v13 = i766f743a5479fe5f(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, splat(a4 as u32));
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = add64(a3, splat64(60u64 as u64));
				v21 = lda_u32(v20, v17);
				v23 = ceq_r(v21, splat(4294967295u32 as u32));
				v24 = bic_r(v17, v23);
				v25 = any(&v24);
				if v25 {
					v30 = lda_u32(v20, v24);
					v31 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v24, a3, splat(a4 as u32), v30);
					v32 = bsl_w(v24, v31, splat64((0i64 as i64) as u64));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v37, v38, v39, v40, v41) = (v17, splat(a1 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v42 = any(&v37);
					if v42 {
						v48 = cne_r(v38, a2);
						v49 = and_r(v37, v48);
						v50 = any(&v49);
						if v50 {
							v53 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v54 = fla((cx.fp as u64).wrapping_add(12032), 80);
							if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v49, a0, v38);
							v56 = fla((cx.fp as u64).wrapping_add(24064), 80);
							cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v49, 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v49, 80);
							v60 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v61 = bsl_r(v49, v60, v39);
							v62 = i664e472152ad8840(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v49, v53, a3, v35, splat(a4 as u32));
							v63 = v62;
							v64 = and_r(v49, v63);
							v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v40);
							v66 = orr_r(v41, v64);
							v67 = bic_r(v49, v66);
							v68 = bsl_r(v67, v61, v38);
							(v37, v38, v39, v40, v41) = (v67, v68, v61, v65, v66);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v44 = bic_r(v17, v41);
				v45 = bsl_r(v44, splat(if true { u32::MAX } else { 0 }), v40);
				v28 = v45;
				break 'b5;
			}
		} else {
			v28 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v28;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i496554716fb8bcb8(cx: Cx) {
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
	i7f2cb34aff2bdc15(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i496f873523f076a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: i64;
	let mut v14: i64;
	let mut v15: i64;
	let mut v18: i64;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = ia2b78472724dabcc(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = idba4cd94cad987a9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = i93772844712ac6e2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49762a983e4dd470(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v24: u32;
	let mut v28: R<1>;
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
	let mut v66: u32;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<1>;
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
	let mut v103: R<1>;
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
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v184: R<1>;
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
		v24 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v24 as u32), a3), splat(0u32 as u32))));
		v31 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v28), 1);
		v32 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v31, a4);
		v34 = add64(splat64(a0 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
		v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = ceq_r(v35, splat(6u32 as u32));
		v40 = ceq_r(orr_r(v36, ceq_r(v35, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
		v41 = and_r(v2, v40);
		v42 = bic_r(v2, v41);
		v43 = any(&v42);
		if v43 {
			v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v32), 1);
			v47 = ceq_r(v45, splat(8u32 as u32));
			v48 = and_r(v42, v47);
			v49 = bsl_r(v48, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v50 = orr_r(v41, v48);
			v51 = bic_r(v42, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v51, a0, v31);
					v59 = ceq_r(v57, splat(0u32 as u32));
					v60 = and_r(v51, v59);
					v61 = bic_r(v51, v59);
					v62 = any(&v60);
					if v62 {
						v66 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v68 = add_r(splat(v66 as u32), mul_r(splat(4u32 as u32), v31));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v68), 1);
						v72 = add_r(v71, splat(44u32 as u32));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v60, v72), 1);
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
							v81 = add_r(v32, splat(4u32 as u32));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v81), 1);
							v85 = ibeb73b3ae1b882a8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, v84);
							v86 = bsl_r(v61, v85, splat(4294967295u32 as u32));
							v87 = ceq_r(v86, splat(4294967295u32 as u32));
							v88 = v87;
							v89 = bic_r(v61, v88);
							v90 = any(&v89);
							if v90 {
								v103 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
								v106 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v89, v103), 1);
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
							v122 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v86), splat(4u32 as u32))));
							v125 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v122), 1);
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
								v149 = add_r(v32, splat(12u32 as u32));
								v152 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v145, v149), 1);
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
									v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v96), splat(7u32 as u32))));
									v169 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v160, v166), 1);
									v171 = ceq_r(v169, splat(4294967295u32 as u32));
									v172 = bic_r(v160, v171);
									v173 = any(&v172);
									if v173 {
										v184 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v169), splat(4u32 as u32))));
										v187 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v172, v184), 1);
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

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4977d39d6a90cef3(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v36: R<1>;
	let mut v50: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v74: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v79: bool;
	let mut v132: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v81: R<1>;
	let mut v121: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v172: bool;
	let mut v106: R<1>;
	let mut v109: R<2>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v118: u32;
	let mut v166: u32;
	let mut v183: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v174: R<2>;
	let mut v226: R<1>;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v230: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v223: u32;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v243: R<2>;
	let mut v261: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: u32;
	v4 = k;
	v8 = 0u32;
	v20 = fla((cx.fp as u64).wrapping_add(6656), 216);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v22 = add64(a0, splat64(184u64 as u64));
	v23 = lda_u64(v22, v4);
	v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v4);
	v26 = lda_u64(v22, v4);
	v28 = lda_u32(add64(v26, splat64(24u64 as u64)), v4);
	(v30, v31, v32, v33) = (v4, 0u32, splat(v8 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v30);
			if v34 {
				v45 = clt_r(splat(v31 as u32), v28);
				v46 = and_r(v30, v45);
				v47 = any(&v46);
				if v47 {
					'b12: {
						v50 = lda_u64(v22, v46);
						v55 = lda_u32(add64(v50, splat64(((64u32.wrapping_add(v31.wrapping_mul(16u32)) as u64)) as u64)), v46);
						v56 = bsl_r(v46, v55, v32);
						v58 = cne_r(v56, splat(8u32 as u32));
						v59 = and_r(v46, v58);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v64 = lda_u64(v22, v60);
							v65 = add64(v20, splat64(56u64 as u64));
							v66 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
							v70 = if49bf8a39e6a1518(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v60, v64, v31, add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
							v71 = ceq_r(v70, v25);
							(v76, v77, v78) = (v60, 0u32, v71);
							'l11: loop {
								'b24: {
									v79 = any(&v76);
									if v79 {
										v101 = and_r(clt_r(splat(v77 as u32), v70), v78);
										v102 = and_r(v76, v101);
										v103 = any(&v102);
										if v103 {
											v106 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
											v109 = add64(v65, mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v113 = lda_u32(add64(v109, splat64((((v77 as u64)).wrapping_mul(4u64)) as u64)), v102);
											v115 = bsl_r(v102, ceq_r(v113, splat(v77 as u32)), v78);
											if v103 {
												v118 = v77.wrapping_add(1u32);
												(v76, v77, v78) = (v102, v118, v115);
												continue 'l11;
											} else {
												v81 = v115;
												break 'b24;
											}
										} else {
											v81 = v78;
											break 'b24;
										}
									} else {
										v81 = v78;
										break 'b24;
									}
								}
								v83 = bsl_r(v60, orr_r(v33, v81), v33);
								v84 = add64(v20, splat64(36u64 as u64));
								v85 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v84, mul64(cat_w(v85, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, splat(8u32 as u32));
								v90 = add64(v20, splat64(16u64 as u64));
								v91 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v60, add_r(v91, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v90, mul64(cat_w(v91, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, v70);
								v74 = v83;
								break 'b12;
							}
						} else {
							v74 = v33;
							break 'b12;
						}
					}
					if v47 {
						v121 = v31.wrapping_add(1u32);
						(v30, v31, v32, v33) = (v46, v121, v56, v74);
						continue 'l1;
					} else {
						v36 = v74;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		'b14: {
			v37 = cle_r(v25, splat(8u32 as u32));
			v40 = and_r(v37, ceq_r(v36, R([vdupq_n_u32(0); 1])));
			v41 = and_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				(v130, v131) = (v41, 0u32);
				'l13: loop {
					'b27: {
						v132 = any(&v130);
						if v132 {
							v150 = clt_r(splat(v131 as u32), v25);
							v151 = and_r(v130, v150);
							v152 = any(&v151);
							if v152 {
								v155 = add64(v20, splat64(56u64 as u64));
								v156 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v159 = add64(v155, mul64(cat_w(v156, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v159, splat64((((v131 as u64)).wrapping_mul(4u64)) as u64)), v151, splat(v131 as u32));
								if v152 {
									v166 = v131.wrapping_add(1u32);
									(v130, v131) = (v151, v166);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v134 = add64(v20, splat64(36u64 as u64));
					v135 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
					sta_u32(add64(v134, mul64(cat_w(v135, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, splat(8u32 as u32));
					v140 = add64(v20, splat64(16u64 as u64));
					v141 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v41, add_r(v141, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v140, mul64(cat_w(v141, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, v25);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v126 = fla((cx.fp as u64).wrapping_add(6660), 216);
		v127 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u32(v4, v127, |j| (((cx.fp as u64).wrapping_add(6660)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v169, v170, v171) = (v4, 0u32, splat(v8 as u32));
		'l21: loop {
			'b36: {
				v172 = any(&v169);
				if v172 {
					v178 = clt_r(splat(v170 as u32), v28);
					v179 = and_r(v169, v178);
					v180 = any(&v179);
					if v180 {
						'b40: {
							v183 = lda_u64(v22, v179);
							v188 = lda_u32(add64(v183, splat64(((64u32.wrapping_add(v170.wrapping_mul(16u32)) as u64)) as u64)), v179);
							v189 = bsl_r(v179, v188, v171);
							v192 = ceq_r(and_r(v189, splat(1u32 as u32)), splat(0u32 as u32));
							v193 = and_r(v179, v192);
							v194 = bic_r(v179, v193);
							v195 = any(&v194);
							if v195 {
								v198 = add64(v20, splat64(36u64 as u64));
								v199 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v198, mul64(cat_w(v199, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v194, v189);
								v204 = add64(v20, splat64(16u64 as u64));
								v205 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v208 = add64(v204, mul64(cat_w(v205, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v209 = lda_u64(v22, v194);
								v210 = add64(v20, splat64(56u64 as u64));
								v211 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								v215 = if49bf8a39e6a1518(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v194, v209, v170, add64(v210, mul64(cat_w(v211, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
								sta_u32(v208, v194, v215);
								v217 = ld_u32(((cx.fp as u64).wrapping_add(6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v194, add_r(v217, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v180 {
							v223 = v170.wrapping_add(1u32);
							(v169, v170, v171) = (v179, v223, v189);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v174 = fla((cx.fp as u64).wrapping_add(6668), 216);
			{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v226, v227, v228, v229) = (v4, 0u32, splat(v8 as u32), splat(v8 as u32));
			'l39: loop {
				'b47: {
					v230 = any(&v226);
					if v230 {
						v247 = clt_r(splat(v227 as u32), v28);
						v248 = and_r(v226, v247);
						v249 = any(&v248);
						if v249 {
							'b50: {
								v252 = lda_u64(v22, v248);
								v254 = lda_u32(add64(v252, splat64(12u64 as u64)), v248);
								v255 = cne_r(v254, splat(0u32 as u32));
								v256 = v255;
								v257 = and_r(v248, v256);
								v258 = any(&v257);
								if v258 {
									v261 = lda_u64(v22, v257);
									v266 = lda_u32(add64(v261, splat64(((64u32.wrapping_add(v227.wrapping_mul(16u32)) as u64)) as u64)), v257);
									v267 = bsl_r(v257, v266, v228);
									v269 = bsl_r(v257, ceq_r(v267, splat(32u32 as u32)), v255);
									(v272, v273) = (v269, v267);
									break 'b50;
								} else {
									(v272, v273) = (v255, v228);
									break 'b50;
								}
							}
							v274 = v272;
							v275 = and_r(v248, v274);
							v276 = bic_r(v248, v274);
							v278 = bsl_r(v276, splat(0u32 as u32), bsl_r(v275, splat(1u32 as u32), v229));
							v279 = ld_u32(((cx.fp as u64).wrapping_add(6668)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v248, add_r(v279, v278), |j| (((cx.fp as u64).wrapping_add(6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v249 {
								v283 = v227.wrapping_add(1u32);
								(v226, v227, v228, v229) = (v248, v283, v273, v278);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v232 = fla((cx.fp as u64).wrapping_add(6664), 216);
				v233 = ld_u32(((cx.fp as u64).wrapping_add(6668)) as *const u8, iota(0), 216);
				v234 = lda_u64(v22, v4);
				v236 = lda_u32(add64(v234, splat64(12u64 as u64)), v4);
				v238 = ceq_r(v236, splat(3u32 as u32));
				v239 = bic_r(v4, v238);
				{ let i = words1(iota(0)); stj_u32(v4, add_r(v233, bsl_r(v239, splat(0u32 as u32), v25)), |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v243 = fla((cx.fp as u64).wrapping_add(15360), 216);
				cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(6656), &v4, 216);
				return ;
			}
		}
	}
}

