//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_few_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9667add560755ad2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<2>;
	let mut v72: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

/// `member_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i966c9a9fa80bcb6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8_o(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 1]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = i859f1f9e8f137cca(cx, fp.wrapping_add(6144), v22, a0, a1, a3);
					v32 = and_r(R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i00a18648aa58b193(cx, fp.wrapping_add(6144), v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 1]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = i073c1032cadbf235(cx, fp.wrapping_add(0), v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `po_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96ce676b98ebdd8c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v11: bool;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v22: R<1>;
	let mut v48: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v11 = false;
	v12 = i564f798ad43370cc(cx, fp.wrapping_add(10752), v3, a0, a1, a2);
	(v14, v15, v16, v17) = (v3, 0u32, splat(if v11 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), v12);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = fla((fp as u64).wrapping_add(9984), 8);
					{ let o = ld64n((fp as u64).wrapping_add(9984) as u64); st64n((fp as u64).wrapping_add(9984) as u64, bsl_w(v27, splat64((0i64 as i64) as u64), o)); }
					v33 = ic3ccd915091ec3d4(cx, fp.wrapping_add(10752), v27, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v15, v31);
					v34 = ceq_r(v33, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v27, v35);
					v37 = ld64n((fp as u64).wrapping_add(9984) as u64);
					v40 = and_r(v34, eq64(v37, a3));
					v41 = and_r(v27, v40);
					v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v16);
					v43 = orr_r(v17, v41);
					v44 = bic_r(v27, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v20, v21) = (v43, v42);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v3, v20);
		return bsl_r(v22, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96de47f72808598a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v27: R<1>;
	let mut v58: R<1>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<1>;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v187: u32;
	let mut v188: bool;
	let mut v239: bool;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v248: u32;
	let mut v251: u64;
	let mut v252: u32;
	let mut v254: bool;
	let mut v291: bool;
	let mut v204: u32;
	let mut v208: u32;
	let mut v209: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v259: u32;
	let mut v264: u32;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v339: R<1>;
	let mut v340: u32;
	let mut v227: bool;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: u32;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v300: u32;
	let mut v304: u32;
	let mut v305: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v311: u32;
	let mut v313: bool;
	let mut v341: bool;
	let mut v232: R<1>;
	let mut v234: u32;
	let mut v278: u32;
	let mut v316: bool;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v350: u32;
	let mut v354: u32;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v381: bool;
	let mut v286: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v396: u32;
	let mut v399: u32;
	let mut v403: u32;
	let mut v407: u32;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v336: u32;
	let mut v371: u32;
	let mut v416: bool;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v434: bool;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v569: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v544: u32;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v447: u32;
	let mut v451: u32;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v465: u32;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v471: u32;
	let mut v586: u32;
	let mut v589: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v605: R<1>;
	let mut v606: i64;
	let mut v607: i32;
	let mut v608: i64;
	let mut v609: u32;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v914: u64;
	let mut v915: u32;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: bool;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v633: bool;
	let mut v647: R<1>;
	let mut v648: u32;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v956: u64;
	let mut v958: u32;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v541: u32;
	let mut v492: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v657: bool;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v500: bool;
	let mut v503: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v911: u32;
	let mut v517: u32;
	let mut v521: u32;
	let mut v522: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v528: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v665: u32;
	let mut v670: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v679: u32;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v693: u32;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v699: u32;
	let mut v534: bool;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v539: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v721: u64;
	let mut v722: u32;
	let mut v725: R<1>;
	let mut v726: u32;
	let mut v727: R<1>;
	let mut v908: u32;
	let mut v728: bool;
	let mut v756: bool;
	let mut v730: R<1>;
	let mut v760: R<1>;
	let mut v763: R<1>;
	let mut v731: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v745: u64;
	let mut v746: u32;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: u32;
	let mut v751: R<1>;
	let mut v752: u32;
	let mut v754: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v768: bool;
	let mut v871: R<1>;
	let mut v872: u32;
	let mut v873: R<1>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v815: bool;
	let mut v776: u32;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v874: bool;
	let mut v820: u32;
	let mut v821: u32;
	let mut v822: bool;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v828: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v876: R<1>;
	let mut v834: bool;
	let mut v835: R<1>;
	let mut v838: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v788: u32;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v844: R<1>;
	let mut v850: R<1>;
	let mut v897: u32;
	let mut v900: R<1>;
	let mut v902: R<2>;
	let mut v903: R<1>;
	let mut v851: bool;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v864: R<1>;
	let mut v866: R<1>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(61440);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(44544), v27, v88.wrapping_sub(v89));
	v92 = fla((fp as u64).wrapping_add(7936), 176);
	v93 = (l64(v92)[first(&v27) & 7] as u64);
	core::ptr::copy((v93 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v95 = i1589d6829c219f01(cx, fp.wrapping_add(44544), v27, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = i31c96e1c255d59d3(cx, fp.wrapping_add(44544), v27, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v86) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v115 = v114.wrapping_add(360u64);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v27, v136);
			v138 = bic_r(v27, v137);
			v139 = any(&v138);
			if v139 {
				v142 = cne_r(v129, splat(0u32 as u32));
				v143 = and_r(v138, v142);
				v144 = orr_r(v137, v143);
				v145 = bic_r(v138, v144);
				v146 = any(&v145);
				if v146 {
					v149 = (fp as u64).wrapping_add(26880);
					v150 = (fp as u64).wrapping_add(59392);
					i142df456f1c1f642(cx, fp.wrapping_add(44544), v145, v88, v106, v149.wrapping_sub(v150));
					v154 = (((v149.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v156 = (((v103.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v157 = i3da52405010071fc(cx, fp.wrapping_add(44544), v145, v88, v156);
					v158 = i9de0fb19874b829b(cx, fp.wrapping_add(44544), v145, v88, v106);
					v160 = (((v157.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v161 = v157.wrapping_add(504u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					(v165, v166) = (v145, 0u32);
					'l12: loop {
						'b17: {
							v167 = any(&v165);
							if v167 {
								v170 = splat(if ((v166 < v158)) { u32::MAX } else { 0 });
								v171 = and_r(v165, v170);
								v172 = any(&v171);
								if v172 {
									'b22: {
										v176 = 2784u32.wrapping_add(16u32.wrapping_mul(v166));
										v179 = (((v157.wrapping_add(((v176 as u64))) as u64)) as *const u32).read_unaligned();
										v183 = (((v157.wrapping_add(((v176.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v187 = (((v157.wrapping_add(((v176.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v188 = (v187 == 0u32);
										if v188 {
											v192 = bsl_r(v171, splat(if ((v183 > 0u32)) { u32::MAX } else { 0 }), splat(if v188 { u32::MAX } else { 0 }));
											v195 = v192;
											break 'b22;
										} else {
											v195 = splat(if v188 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									'b34: {
										v196 = v195;
										v197 = and_r(v171, v196);
										v198 = any(&v197);
										if v198 {
											'b39: {
												v204 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v179)) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (((v157.wrapping_add(((v204.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v209 = (v208 != 0u32);
												v210 = splat(if v209 { u32::MAX } else { 0 });
												v211 = and_r(v197, v210);
												v212 = any(&v211);
												if v212 {
													v227 = i3ce3ad7665636a95(cx, fp.wrapping_add(44544), v211, v157, v204);
													v228 = bsl_r(v211, splat(if v227 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
													v231 = v228;
													break 'b39;
												} else {
													v231 = splat(if v209 { u32::MAX } else { 0 });
													break 'b39;
												}
											}
											v232 = bsl_r(v197, v231, splat(if false { u32::MAX } else { 0 }));
											v215 = v232;
											break 'b34;
										} else {
											v215 = splat(if false { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v218 = v157.wrapping_add(((v176.wrapping_add(8u32) as u64)));
									v219 = v215;
									v220 = bic_r(v171, v219);
									v222 = (words1(bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32)))[first(&v171) & 7] as u32);
									(((v218 as u64)) as *mut u32).write_unaligned(v222);
									v224 = bic_r(v171, v144);
									v225 = any(&v224);
									if v225 {
										v234 = v166.wrapping_add(1u32);
										(v165, v166) = (v224, v234);
										continue 'l12;
									} else {
										(v237, v238) = (v145, 0u32);
										break 'b17;
									}
								} else {
									(v237, v238) = (v145, 0u32);
									break 'b17;
								}
							} else {
								(v237, v238) = (v145, 0u32);
								break 'b17;
							}
						}
						'l17: loop {
							'b25: {
								v239 = any(&v237);
								if v239 {
									v242 = splat(if ((v238 < v158)) { u32::MAX } else { 0 });
									v243 = and_r(v237, v242);
									v244 = any(&v243);
									if v244 {
										'b35: {
											v248 = 2784u32.wrapping_add(16u32.wrapping_mul(v238));
											v251 = v157.wrapping_add(((v248.wrapping_add(8u32) as u64)));
											v252 = (((v251 as u64)) as *const u32).read_unaligned();
											v254 = (((v252 & 1u32)) != 0u32);
											if v254 {
												v259 = (((v157.wrapping_add(((v248 as u64))) as u64)) as *const u32).read_unaligned();
												v264 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v259)) as u64))) as u64)) as *const u32).read_unaligned();
												v268 = (((v157.wrapping_add(((v264.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v269 = i8cad702fbca140eb(cx, fp.wrapping_add(46592), v243, v157, v158, v160, v268, v268);
												v270 = bsl_r(v243, splat(if v269 { u32::MAX } else { 0 }), splat(if v254 { u32::MAX } else { 0 }));
												v273 = v270;
												break 'b35;
											} else {
												v273 = splat(if v254 { u32::MAX } else { 0 });
												break 'b35;
											}
										}
										'b48: {
											v274 = v273;
											v275 = and_r(v243, v274);
											v276 = any(&v275);
											if v276 {
												v278 = (((v251 as u64)) as *const u32).read_unaligned();
												(((v251 as u64)) as *mut u32).write_unaligned(((v278 | 2u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v283 = bic_r(v243, v144);
										v284 = any(&v283);
										if v284 {
											v286 = v238.wrapping_add(1u32);
											(v237, v238) = (v283, v286);
											continue 'l17;
										} else {
											(v289, v290) = (v145, 0u32);
											break 'b25;
										}
									} else {
										(v289, v290) = (v145, 0u32);
										break 'b25;
									}
								} else {
									(v289, v290) = (v145, 0u32);
									break 'b25;
								}
							}
							'l25: loop {
								'b38: {
									v291 = any(&v289);
									if v291 {
										v294 = splat(if ((v290 < v158)) { u32::MAX } else { 0 });
										v295 = and_r(v289, v294);
										v296 = any(&v295);
										if v296 {
											'b49: {
												v300 = 2784u32.wrapping_add(16u32.wrapping_mul(v290));
												v304 = (((v157.wrapping_add(((v300.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v305 = (v304 == 0u32);
												v306 = splat(if v305 { u32::MAX } else { 0 });
												v307 = and_r(v295, v306);
												v311 = (((base_on(&v307, (v157.wrapping_add(((v300.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v313 = (v305 & ((v311 > 0u32)));
												if v313 {
													v316 = i802d95419415ae6a(cx, fp.wrapping_add(44544), v295, v157, v158, v160, v290);
													v317 = bsl_r(v295, splat(if v316 { u32::MAX } else { 0 }), splat(if v313 { u32::MAX } else { 0 }));
													v320 = v317;
													break 'b49;
												} else {
													v320 = splat(if v313 { u32::MAX } else { 0 });
													break 'b49;
												}
											}
											'b61: {
												v321 = v320;
												v322 = and_r(v295, v321);
												v323 = any(&v322);
												if v323 {
													v327 = v157.wrapping_add(((v300.wrapping_add(8u32) as u64)));
													v328 = (((v327 as u64)) as *const u32).read_unaligned();
													(((v327 as u64)) as *mut u32).write_unaligned(((v328 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v333 = bic_r(v295, v144);
											v334 = any(&v333);
											if v334 {
												v336 = v290.wrapping_add(1u32);
												(v289, v290) = (v333, v336);
												continue 'l25;
											} else {
												(v339, v340) = (v145, 0u32);
												break 'b38;
											}
										} else {
											(v339, v340) = (v145, 0u32);
											break 'b38;
										}
									} else {
										(v339, v340) = (v145, 0u32);
										break 'b38;
									}
								}
								'l38: loop {
									'b52: {
										v341 = any(&v339);
										if v341 {
											v344 = splat(if ((v340 < v158)) { u32::MAX } else { 0 });
											v345 = and_r(v339, v344);
											v346 = any(&v345);
											if v346 {
												'b62: {
													v350 = 2784u32.wrapping_add(16u32.wrapping_mul(v340));
													v354 = (((v157.wrapping_add(((v350.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v357 = splat(if ((((v354 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v358 = and_r(v345, v357);
													v359 = any(&v358);
													if v359 {
														(((v157.wrapping_add(((v350.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v368 = bic_r(v345, v144);
												v369 = any(&v368);
												if v369 {
													v371 = v340.wrapping_add(1u32);
													(v339, v340) = (v368, v371);
													continue 'l38;
												} else {
													(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v381 = any(&v374);
											if v381 {
												v390 = splat(if ((v375 < v158)) { u32::MAX } else { 0 });
												v391 = and_r(v374, v390);
												v392 = any(&v391);
												if v392 {
													'b75: {
														v396 = 2784u32.wrapping_add(16u32.wrapping_mul(v375));
														v399 = (((v157.wrapping_add(((v396 as u64))) as u64)) as *const u32).read_unaligned();
														v403 = (((v157.wrapping_add(((v396.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v407 = (((v157.wrapping_add(((v396.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v409 = splat(if ((v407 != 0u32)) { u32::MAX } else { 0 });
														v410 = and_r(v391, v409);
														v411 = bic_r(v391, v410);
														v412 = bic_r(v411, v144);
														v413 = any(&v412);
														if v413 {
															v416 = i0a1d411ed3c061bd(cx, fp.wrapping_add(44544), v412, v157, v158, v160, v375);
															(v427, v428, v429, v430, v431, v432, v433) = (v412, 0u32, v376, v377, v378, v379, v380);
															'l74: loop {
																v434 = any(&v427);
																if v434 {
																	v437 = splat(if ((v428 < v403)) { u32::MAX } else { 0 });
																	v438 = and_r(v427, v437);
																	v439 = any(&v438);
																	if v439 {
																		'b100: {
																			'b96: {
																				v447 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v399.wrapping_add(v428))) as u64))) as u64)) as *const u32).read_unaligned();
																				v451 = (((v157.wrapping_add(((v447.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v453 = splat(if ((v451 == 0u32)) { u32::MAX } else { 0 });
																				v454 = and_r(v438, v453);
																				v455 = bic_r(v438, v454);
																				v457 = splat(if ((v451 == 2u32)) { u32::MAX } else { 0 });
																				v458 = and_r(v455, v457);
																				v459 = bsl_r(v458, splat(3u32 as u32), splat(0u32 as u32));
																				v460 = orr_r(v454, v458);
																				v461 = bic_r(v455, v460);
																				v465 = (((base_on(&v461, (v157.wrapping_add(((v447.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v467 = splat(if ((v465 == 4294967295u32)) { u32::MAX } else { 0 });
																				v468 = bic_r(v461, v467);
																				v471 = (words1(bsl_r(v461, bsl_r(v468, splat(2u32 as u32), splat(1u32 as u32)), v459))[first(&v438) & 7] as u32);
																				if v416 {
																					if ((v471 == 3u32)) {
																						(v480, v481, v482, v483, v484) = (v429, v430, v431, v432, v433);
																						break 'b100;
																					} else {
																						break 'b96;
																					}
																				} else {
																					break 'b96;
																				}
																			}
																			if v439 {
																				'b114: {
																					if ((v471 == 0u32)) {
																						v492 = bsl_r(v438, add_r(v429, splat(1u32 as u32)), v429);
																						(v496, v497, v498, v499) = (v492, v430, v431, v432);
																						break 'b114;
																					} else {
																						if ((v471 == 1u32)) {
																							v503 = bsl_r(v438, add_r(v430, splat(1u32 as u32)), v430);
																							(v496, v497, v498, v499) = (v429, v503, v431, v432);
																							break 'b114;
																						} else {
																							if ((v471 == 2u32)) {
																								v508 = bsl_r(v438, add_r(v431, splat(1u32 as u32)), v431);
																								(v496, v497, v498, v499) = (v429, v430, v508, v432);
																								break 'b114;
																							} else {
																								v511 = bsl_r(v438, add_r(v432, splat(1u32 as u32)), v432);
																								(v496, v497, v498, v499) = (v429, v430, v431, v511);
																								break 'b114;
																							}
																						}
																					}
																				}
																				'b129: {
																					v500 = (v471 == 2u32);
																					if v500 {
																						'b132: {
																							v517 = (((v157.wrapping_add(((v447.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v521 = (((v157.wrapping_add(((v447.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v522 = (v517 == v521);
																							v523 = splat(if v522 { u32::MAX } else { 0 });
																							v524 = bic_r(v438, v523);
																							v525 = any(&v524);
																							if v525 {
																								v534 = i8cad702fbca140eb(cx, fp.wrapping_add(46592), v524, v157, v158, v160, v517, v521);
																								v535 = bsl_r(v524, splat(if v534 { u32::MAX } else { 0 }), splat(if v522 { u32::MAX } else { 0 }));
																								v538 = v535;
																								break 'b132;
																							} else {
																								v538 = splat(if v522 { u32::MAX } else { 0 });
																								break 'b132;
																							}
																						}
																						v539 = bsl_r(v438, v538, splat(if v500 { u32::MAX } else { 0 }));
																						v528 = v539;
																						break 'b129;
																					} else {
																						v528 = splat(if v500 { u32::MAX } else { 0 });
																						break 'b129;
																					}
																				}
																				v529 = v528;
																				v530 = and_r(v438, v529);
																				v532 = bsl_r(v530, add_r(v433, splat(1u32 as u32)), v433);
																				(v480, v481, v482, v483, v484) = (v496, v497, v498, v499, v532);
																				break 'b100;
																			} else {
																				(v480, v481, v482, v483, v484) = (v429, v430, v431, v432, v433);
																				break 'b100;
																			}
																		}
																		v485 = bic_r(v438, v144);
																		v486 = any(&v485);
																		if v486 {
																			v541 = v428.wrapping_add(1u32);
																			(v427, v428, v429, v430, v431, v432, v433) = (v485, v541, v480, v481, v482, v483, v484);
																			continue 'l74;
																		} else {
																			(v419, v420, v421, v422, v423) = (v480, v481, v482, v483, v484);
																			break 'b75;
																		}
																	} else {
																		(v419, v420, v421, v422, v423) = (v429, v430, v431, v432, v433);
																		break 'b75;
																	}
																} else {
																	(v419, v420, v421, v422, v423) = (v429, v430, v431, v432, v433);
																	break 'b75;
																}
															}
														} else {
															(v419, v420, v421, v422, v423) = (v376, v377, v378, v379, v380);
															break 'b75;
														}
													}
													v424 = bic_r(v391, v144);
													v425 = any(&v424);
													if v425 {
														v544 = v375.wrapping_add(1u32);
														(v374, v375, v376, v377, v378, v379, v380) = (v424, v544, v419, v420, v421, v422, v423);
														continue 'l52;
													} else {
														(v383, v384, v385, v386, v387) = (v419, v420, v421, v423, v422);
														break 'b65;
													}
												} else {
													(v383, v384, v385, v386, v387) = (v376, v377, v378, v380, v379);
													break 'b65;
												}
											} else {
												(v383, v384, v385, v386, v387) = (v376, v377, v378, v380, v379);
												break 'b65;
											}
										}
										if v146 {
											v548 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v383));
											v550 = add_r(v548, mul_r(splat(4u32 as u32), v384));
											v552 = add_r(v550, mul_r(splat(4u32 as u32), v385));
											(v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v386, splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v569 = any(&v555);
													if v569 {
														v580 = splat(if ((v556 < v158)) { u32::MAX } else { 0 });
														v581 = and_r(v555, v580);
														v582 = any(&v581);
														if v582 {
															'b97: {
																v586 = 2784u32.wrapping_add(16u32.wrapping_mul(v556));
																v589 = (((v157.wrapping_add(((v586 as u64))) as u64)) as *const u32).read_unaligned();
																v593 = (((v157.wrapping_add(((v586.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v597 = (((v157.wrapping_add(((v586.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v599 = splat(if ((v597 != 0u32)) { u32::MAX } else { 0 });
																v600 = and_r(v581, v599);
																v601 = any(&v600);
																if v601 {
																	v605 = bsl_r(v600, add_r(v557, splat(1u32 as u32)), v557);
																	v606 = i5763a414063836ad(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 0u32);
																	v607 = (v606 as i32);
																	v608 = i5763a414063836ad(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 1u32);
																	v609 = (v608 as u32);
																	v610 = ceq_r(v558, splat(0u32 as u32));
																	v612 = orr_r(v610, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(splat(v607 as u32).0[r]), vreinterpretq_s32_u32(v559.0[r])) }]));
																	v613 = ceq_r(splat(v607 as u32), v559);
																	v617 = orr_r(v612, and_r(v613, clt_r(splat(v609 as u32), v560)));
																	v618 = and_r(v600, v617);
																	v619 = bsl_r(v618, splat(v607 as u32), v559);
																	v620 = bsl_r(v618, splat(v609 as u32), v560);
																	v621 = bsl_r(v618, splat(v597 as u32), v558);
																	(v624, v625, v626, v627, v628) = (v600, v605, v621, v619, v620);
																	break 'b97;
																} else {
																	(v624, v625, v626, v627, v628) = (v58, v557, v558, v559, v560);
																	break 'b97;
																}
															}
															'b111: {
																v629 = bic_r(v581, v624);
																v630 = bic_r(v629, v144);
																v631 = any(&v630);
																if v631 {
																	v633 = i0a1d411ed3c061bd(cx, fp.wrapping_add(44544), v630, v157, v158, v160, v556);
																	(v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v630, 0u32, v561, v562, v563, v564, v565, v566, v567, v568);
																	'l110: loop {
																		v657 = any(&v647);
																		if v657 {
																			v660 = splat(if ((v648 < v593)) { u32::MAX } else { 0 });
																			v661 = and_r(v647, v660);
																			v662 = any(&v661);
																			if v662 {
																				'b136: {
																					'b135: {
																						v665 = v589.wrapping_add(v648);
																						v670 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v665)) as u64))) as u64)) as *const u32).read_unaligned();
																						v674 = (((v157.wrapping_add(((v670.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v675 = v670.wrapping_add(48u32);
																						v679 = (((v157.wrapping_add(((v670.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v681 = splat(if ((v679 == 0u32)) { u32::MAX } else { 0 });
																						v682 = and_r(v661, v681);
																						v683 = bic_r(v661, v682);
																						v685 = splat(if ((v679 == 2u32)) { u32::MAX } else { 0 });
																						v686 = and_r(v683, v685);
																						v687 = bsl_r(v686, splat(3u32 as u32), splat(0u32 as u32));
																						v688 = orr_r(v682, v686);
																						v689 = bic_r(v683, v688);
																						v693 = (((base_on(&v689, (v157.wrapping_add(((v670.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v695 = splat(if ((v693 == 4294967295u32)) { u32::MAX } else { 0 });
																						v696 = bic_r(v689, v695);
																						v699 = (words1(bsl_r(v689, bsl_r(v696, splat(2u32 as u32), splat(1u32 as u32)), v687))[first(&v661) & 7] as u32);
																						if v633 {
																							if ((v699 == 3u32)) {
																								(v708, v709, v710, v711, v712, v713, v714, v715) = (v649, v650, v651, v652, v653, v654, v655, v656);
																								break 'b136;
																							} else {
																								break 'b135;
																							}
																						} else {
																							break 'b135;
																						}
																					}
																					if v662 {
																						v721 = v157.wrapping_add(((v670.wrapping_add(8u32) as u64)));
																						v722 = (((v721 as u64)) as *const u32).read_unaligned();
																						(v725, v726, v727) = (v661, 0u32, splat(4294967295u32 as u32));
																						'l141: loop {
																							'b146: {
																								v728 = any(&v725);
																								if v728 {
																									'b147: {
																										v756 = (v726 < 8u32);
																										if v756 {
																											v760 = bsl_r(v725, ceq_r(v727, splat(4294967295u32 as u32)), splat(if v756 { u32::MAX } else { 0 }));
																											v763 = v760;
																											break 'b147;
																										} else {
																											v763 = splat(if v756 { u32::MAX } else { 0 });
																											break 'b147;
																										}
																									}
																									v764 = v763;
																									v765 = and_r(v725, v764);
																									v766 = any(&v765);
																									if v766 {
																										'b160: {
																											v768 = (v722 != 0u32);
																											if v768 {
																												v776 = (((v157.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v726))) as u64))) as u64)) as *const u32).read_unaligned();
																												v778 = bsl_r(v765, splat(if ((v776 == v722)) { u32::MAX } else { 0 }), splat(if v768 { u32::MAX } else { 0 }));
																												v781 = v778;
																												break 'b160;
																											} else {
																												v781 = splat(if v768 { u32::MAX } else { 0 });
																												break 'b160;
																											}
																										}
																										v782 = v781;
																										v783 = and_r(v765, v782);
																										v784 = bsl_r(v783, splat(v726 as u32), v727);
																										v785 = bic_r(v765, v144);
																										v786 = any(&v785);
																										if v786 {
																											v788 = v726.wrapping_add(1u32);
																											(v725, v726, v727) = (v785, v788, v784);
																											continue 'l141;
																										} else {
																											v730 = v784;
																											break 'b146;
																										}
																									} else {
																										v730 = v727;
																										break 'b146;
																									}
																								} else {
																									v730 = v727;
																									break 'b146;
																								}
																							}
																							'b152: {
																								v731 = bic_r(v661, v144);
																								if any(&v731) { (((v157.wrapping_add(((v670.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v730)[last(&v731)] as u32)); }
																								v736 = ceq_r(v730, splat(4294967295u32 as u32));
																								v737 = (v699 == 0u32);
																								v739 = and_r(v736, splat(if v737 { u32::MAX } else { 0 }));
																								v740 = and_r(v731, v739);
																								v742 = bsl_r(v740, add_r(v649, splat(1u32 as u32)), v649);
																								v745 = v157.wrapping_add(((v670.wrapping_add(28u32) as u64)));
																								v746 = (((base_on(&v731, (v745 as u64)) as u64)) as *const u32).read_unaligned();
																								v748 = cgt_r(splat(v746 as u32), v650);
																								v749 = and_r(v731, v748);
																								v750 = (((base_on(&v749, (v745 as u64)) as u64)) as *const u32).read_unaligned();
																								v751 = bsl_r(v749, splat(v750 as u32), v650);
																								v752 = ib66b28ff471ff25e(cx, fp.wrapping_add(44544), v731, v157, v670);
																								v754 = bsl_r(v731, add_r(v651, splat(v752 as u32)), v651);
																								if v737 {
																									v792 = bsl_r(v731, add_r(v652, splat(1u32 as u32)), v652);
																									v794 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v652));
																									{ let i = words1(v794); stj_u32(v731, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v801, v802, v803, v804, v805) = (v792, v653, v654, v655, v656);
																									break 'b152;
																								} else {
																									if ((v699 == 1u32)) {
																										v808 = bsl_r(v731, add_r(v653, splat(1u32 as u32)), v653);
																										v810 = add_r(v548, mul_r(splat(4u32 as u32), v653));
																										{ let i = words1(v810); stj_u32(v731, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v801, v802, v803, v804, v805) = (v652, v808, v654, v655, v656);
																										break 'b152;
																									} else {
																										'b165: {
																											v815 = (v699 == 2u32);
																											if v815 {
																												'b171: {
																													v820 = (((base_on(&v731, (v157.wrapping_add(((v675.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v821 = (((base_on(&v731, (v721 as u64)) as u64)) as *const u32).read_unaligned();
																													v822 = (v820 == v821);
																													v823 = splat(if v822 { u32::MAX } else { 0 });
																													v824 = bic_r(v731, v823);
																													v825 = any(&v824);
																													if v825 {
																														v834 = i8cad702fbca140eb(cx, fp.wrapping_add(46592), v824, v157, v158, v160, v820, v821);
																														v835 = bsl_r(v824, splat(if v834 { u32::MAX } else { 0 }), splat(if v822 { u32::MAX } else { 0 }));
																														v838 = v835;
																														break 'b171;
																													} else {
																														v838 = splat(if v822 { u32::MAX } else { 0 });
																														break 'b171;
																													}
																												}
																												v839 = bsl_r(v731, v838, splat(if v815 { u32::MAX } else { 0 }));
																												v828 = v839;
																												break 'b165;
																											} else {
																												v828 = splat(if v815 { u32::MAX } else { 0 });
																												break 'b165;
																											}
																										}
																										'b178: {
																											v829 = v828;
																											v830 = and_r(v731, v829);
																											v831 = bic_r(v731, v829);
																											v832 = any(&v830);
																											if v832 {
																												v842 = bsl_r(v830, add_r(v654, splat(1u32 as u32)), v654);
																												v844 = add_r(v550, mul_r(splat(4u32 as u32), v654));
																												{ let i = words1(v844); stj_u32(v830, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v850 = v842;
																												break 'b178;
																											} else {
																												v850 = v654;
																												break 'b178;
																											}
																										}
																										v851 = any(&v831);
																										if v851 {
																											if v815 {
																												v856 = bsl_r(v831, add_r(v655, splat(1u32 as u32)), v655);
																												v858 = add_r(v550, mul_r(splat(4u32 as u32), v655));
																												{ let i = words1(v858); stj_u32(v831, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v801, v802, v803, v804, v805) = (v652, v653, v850, v856, v656);
																												break 'b152;
																											} else {
																												v864 = bsl_r(v831, add_r(v656, splat(1u32 as u32)), v656);
																												v866 = add_r(v552, mul_r(splat(4u32 as u32), v656));
																												{ let i = words1(v866); stj_u32(v831, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v801, v802, v803, v804, v805) = (v652, v653, v850, v655, v864);
																												break 'b152;
																											}
																										} else {
																											(v801, v802, v803, v804, v805) = (v652, v653, v850, v655, v656);
																											break 'b152;
																										}
																									}
																								}
																							}
																							(v871, v872, v873) = (v731, 0u32, splat(v675 as u32));
																							'l157: loop {
																								'b170: {
																									v874 = any(&v871);
																									if v874 {
																										v879 = splat(if ((v872 < v674)) { u32::MAX } else { 0 });
																										v880 = and_r(v871, v879);
																										v881 = any(&v880);
																										if v881 {
																											v884 = add_r(v873, splat(8u32 as u32));
																											v887 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v880, v884), 1);
																											v892 = bsl_r(v880, add_r(v873, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v887)))), v873);
																											v893 = bic_r(v880, v144);
																											v894 = any(&v893);
																											if v894 {
																												v897 = v872.wrapping_add(1u32);
																												(v871, v872, v873) = (v893, v897, v892);
																												continue 'l157;
																											} else {
																												v876 = v892;
																												break 'b170;
																											}
																										} else {
																											v876 = v873;
																											break 'b170;
																										}
																									} else {
																										v876 = v873;
																										break 'b170;
																									}
																								}
																								if v633 {
																									v900 = add_r(v876, splat(12u32 as u32));
																									v902 = add64(splat64(v157 as u64), cat_w(v900, R([vdupq_n_u32(0); 1])));
																									v903 = ld_u32(base_on(&v731, 0u64.wrapping_add((v157 as u64))), ix_on(v731, v900), 1);
																									{ let i = words1(v900); stj_u32(v731, orr_r(v903, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v708, v709, v710, v711, v712, v713, v714, v715) = (v742, v751, v754, v801, v802, v803, v804, v805);
																									break 'b136;
																								} else {
																									(v708, v709, v710, v711, v712, v713, v714, v715) = (v742, v751, v754, v801, v802, v803, v804, v805);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v708, v709, v710, v711, v712, v713, v714, v715) = (v649, v650, v651, v652, v653, v654, v655, v656);
																						break 'b136;
																					}
																				}
																				v716 = bic_r(v661, v144);
																				v717 = any(&v716);
																				if v717 {
																					v908 = v648.wrapping_add(1u32);
																					(v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v716, v908, v708, v709, v710, v711, v712, v713, v714, v715);
																					continue 'l110;
																				} else {
																					(v636, v637, v638, v639, v640, v641, v642, v643) = (v708, v709, v710, v711, v712, v713, v714, v715);
																					break 'b111;
																				}
																			} else {
																				(v636, v637, v638, v639, v640, v641, v642, v643) = (v649, v650, v651, v652, v653, v654, v655, v656);
																				break 'b111;
																			}
																		} else {
																			(v636, v637, v638, v639, v640, v641, v642, v643) = (v649, v650, v651, v652, v653, v654, v655, v656);
																			break 'b111;
																		}
																	}
																} else {
																	(v636, v637, v638, v639, v640, v641, v642, v643) = (v561, v562, v563, v564, v565, v566, v567, v568);
																	break 'b111;
																}
															}
															v644 = bic_r(v581, v144);
															v645 = any(&v644);
															if v645 {
																v911 = v556.wrapping_add(1u32);
																(v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568) = (v644, v911, v625, v626, v627, v628, v636, v637, v638, v639, v640, v641, v642, v643);
																continue 'l76;
															} else {
																(v571, v572, v573, v574, v575, v576, v577) = (v625, v637, v636, v638, v626, v627, v628);
																break 'b87;
															}
														} else {
															(v571, v572, v573, v574, v575, v576, v577) = (v557, v562, v561, v563, v558, v559, v560);
															break 'b87;
														}
													} else {
														(v571, v572, v573, v574, v575, v576, v577) = (v557, v562, v561, v563, v558, v559, v560);
														break 'b87;
													}
												}
												if v146 {
													'b105: {
														v914 = v157.wrapping_add(476u64);
														v915 = i6c1821f58bd264af(cx, fp.wrapping_add(44544), v145, v157, v158);
														(((v914 as u64)) as *mut u32).write_unaligned(v915);
														(((v157.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v571)[last(&v145)] as u32));
														(((v157.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v572)[last(&v145)] as u32));
														(((v157.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v383)[last(&v145)] as u32));
														(((v161 as u64)) as *mut u32).write_unaligned(v162);
														(((v157.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v384)[last(&v145)] as u32));
														(((v157.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v548)[last(&v145)] as u32));
														(((v157.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v385)[last(&v145)] as u32));
														(((v157.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v550)[last(&v145)] as u32));
														(((v157.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v145)] as u32));
														(((v157.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v552)[last(&v145)] as u32));
														(((v157.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v573)[last(&v145)] as u32));
														(((v157.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v145)] as u32));
														(((v157.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v574)[last(&v145)] as u32));
														v943 = cne_r(v575, splat(0u32 as u32));
														v944 = and_r(v145, v943);
														v945 = any(&v944);
														if v945 {
															(((v157.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v575)[last(&v944)] as u32));
															(((v157.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v576)[last(&v944)] as i32));
															(((v157.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v577)[last(&v944)] as u32));
															break 'b105;
														} else {
															break 'b105;
														}
													}
													v956 = v114.wrapping_add(412u64);
													v958 = (((v157.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
													(((v956 as u64)) as *mut u32).write_unaligned(v958.wrapping_sub(320u32));
													v962 = cne_r(v571, splat(0u32 as u32));
													v963 = and_r(v145, v962);
													v964 = any(&v963);
													if v964 {
														(((v115 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v575))[last(&v963)] as u32));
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
									}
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
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i970cc5ae4a3b5b9f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i5d4f6c3549a7980e(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = if38859a716b324d8(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i041b8de5167ba023(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v44 as u64);
					break 'b6;
				} else {
					v47 = i8a72fd3bafc1ddf1(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v47 as u64);
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wv_xown`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97261af7dd495b76(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a2, splat(4u32 as u32));
		v19 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i66bf22d8191d49a1(cx, fp.wrapping_add(10240), v0, v13, v19);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a2, splat(12u32 as u32));
			v29 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = iad53dd0d90417a96(cx, fp.wrapping_add(10240), v38, v13, a0.wrapping_add(200u64), v20);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9733a0c33f20a0dd(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ic16368620e5580b8(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97577bc1400b01a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64) {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	'b3: {
		v2 = k;
		v10 = 0u32;
		v30 = add64(a0, splat64(68u64 as u64));
		v31 = lda_u32(v30, v2);
		v33 = clt_r(a1, v31);
		v34 = bic_r(v2, v33);
		v35 = lda_u32(v30, v34);
		v36 = add64(a0, splat64(80u64 as u64));
		v37 = lda_u32(v36, v34);
		v40 = clt_r(a1, add_r(v35, v37));
		v41 = bic_r(v34, v40);
		v43 = bsl_r(v34, bsl_r(v41, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v44 = lda_u32(v30, v2);
		v46 = clt_r(a1, v44);
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			v50 = lda_u32(v30, v47);
			v51 = lda_u32(v36, v47);
			v54 = clt_r(a1, add_r(v50, v51));
			v55 = and_r(v47, v54);
			v56 = bic_r(v47, v54);
			v57 = lda_u32(v30, v55);
			v58 = sub_r(a1, v57);
			v59 = lda_u32(v30, v56);
			v60 = sub_r(a1, v59);
			v61 = lda_u32(v36, v56);
			v64 = bsl_r(v47, bsl_r(v56, sub_r(v60, v61), v58), splat(0u32 as u32));
			v67 = v64;
			break 'b3;
		} else {
			v67 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v68 = add64(a0, splat64(72u64 as u64));
		v69 = lda_u32(v68, v2);
		v71 = ceq_r(v69, splat(2u32 as u32));
		v72 = bic_r(v2, v71);
		v74 = bsl_r(v72, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]));
		v75 = lda_u32(v68, v2);
		v77 = ceq_r(v75, splat(2u32 as u32));
		v78 = and_r(v2, v77);
		v79 = bic_r(v2, v77);
		v80 = any(&v78);
		if v80 {
			v83 = lda_u32(add64(a0, splat64(64u64 as u64)), v78);
			v84 = sub_r(v83, v74);
			v86 = clt_r(splat(4096u32 as u32), v84);
			v87 = bic_r(v78, v86);
			v88 = bsl_r(v87, v84, splat(4096u32 as u32));
			v91 = v88;
			break 'b6;
		} else {
			v91 = splat(v10 as u32);
			break 'b6;
		}
	}
	v93 = lda_u32(add64(a0, splat64(64u64 as u64)), v79);
	v94 = bsl_r(v79, v93, v91);
	v95 = R([{ let r = 0usize; vshlq_u32(v74.0[r], vdupq_n_s32(-7)) }]);
	v97 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v99 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	v105 = add_r(v97, mul_r(add_r(mul_r(add_r(mul_r(a1, v99), v95), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v106 = fla((fp as u64).wrapping_add(5120), 32);
	v107 = add64(splat64(a4 as u64), v106);
	stj_u32(v2, v43, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v67, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v74, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v94, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v105, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i977c0a5c15f5b740(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v40: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(46080);
		i1a24eaf414c40895(cx, fp.wrapping_add(26112), v3, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v3, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v3, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = i3da52405010071fc(cx, fp.wrapping_add(26112), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v40 = 0u32;
			break 'b3;
		} else {
			v33 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v33 as u64) as *mut u8, 216);
			v35 = (fp as u64).wrapping_add(26296);
			v36 = (((v35 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `part_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97bcb00c07ddb155(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	v0 = k;
	v14 = lda_u64(a0, v0);
	v15 = add64(a0, splat64(56u64 as u64));
	v16 = lda_u32(v15, v0);
	v21 = lda_u32_o(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	v22 = lda_u64(a0, v0);
	v23 = lda_u32(v15, v0);
	v29 = lda_u32_o(add64(v22, cat_w(add_r(v23, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v30 = lda_u64(a0, v0);
	v31 = add64(a0, splat64(48u64 as u64));
	v32 = lda_u32(v31, v0);
	v37 = lda_u32_o(add64(v30, cat_w(add_r(v32, mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v0);
	v38 = lda_u64(a0, v0);
	v39 = lda_u32(v31, v0);
	v44 = lda_u32_o(add64(v38, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v29)), R([vdupq_n_u32(0); 1]))), v0);
	v45 = sub_r(v44, v37);
	v47 = sub_r(sub_r(v29, v21), v45);
	v48 = sub_r(v21, v37);
	v49 = fla((fp as u64).wrapping_add(3072), 24);
	v50 = add64(splat64(a2 as u64), v49);
	stj_u32(v0, v21, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, v29, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, v37, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, v45, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, v47, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	stj_u32(v0, v48, |j| (((fp as u64).wrapping_add(3072).wrapping_add((a2 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 24)) as *mut u8);
	return ;
}

/// `digest_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97deb0b2daf68b5d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = lda_u64_o(a0, v1);
		v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64_o(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]))), R([vdupq_n_u32(0); 1]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64_o(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-6)) }]))), R([vdupq_n_u32(0); 1]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64_o(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `merge_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9885056fb9d4eb51(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: R<1>;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v124: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: u32;
	let mut v183: u32;
	let mut v184: bool;
	let mut v187: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v202: u32;
	v5 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(57856);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(40960), v5, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(8704), 176);
	v62 = (l64(v61)[first(&v5) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i1589d6829c219f01(cx, fp.wrapping_add(40960), v5, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i31c96e1c255d59d3(cx, fp.wrapping_add(40960), v5, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words1(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			v127 = fla((fp as u64).wrapping_add(27904), 216);
			v128 = (fp as u64).wrapping_add(27904);
			v129 = (fp as u64).wrapping_add(60928);
			i141ad6184d17b940(cx, fp.wrapping_add(40960), v5, v57, v72, v75, false, v128.wrapping_sub(v129));
			v133 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v134 = v72.wrapping_add(4u64);
			v135 = (((v134 as u64)) as *const u32).read_unaligned();
			v136 = i3da52405010071fc(cx, fp.wrapping_add(40960), v5, v57, v135);
			v137 = fla((fp as u64).wrapping_add(36864), 64);
			v138 = (fp as u64).wrapping_add(36864);
			v139 = (fp as u64).wrapping_add(44032);
			i4cdf4086ec01e68d(cx, fp.wrapping_add(40960), v5, v136, v133, v138.wrapping_sub(v139));
			v143 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v145 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v147 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v149 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v150 = (((v134 as u64)) as *const u32).read_unaligned();
			v151 = i3da52405010071fc(cx, fp.wrapping_add(40960), v5, v57, v150);
			(v153, v154, v155) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v158 = add_r(splat(v84.wrapping_mul(64u32).wrapping_add(v153) as u32), a30);
					v160 = clt_r(add_r(splat(v153 as u32), a30), splat(64u32 as u32));
					v163 = and_r(v160, clt_r(v158, v133));
					v164 = and_r(v5, v163);
					v165 = bic_r(v5, v163);
					v170 = lda_u32(add64(v143, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v158)), R([vdupq_n_u32(0); 1]))), v164);
					v171 = bsl_r(v165, splat((0i64 as i32) as u32), v170);
					v173 = cne_r(v171, splat((0i64 as i32) as u32));
					v174 = bic_r(v5, v173);
					v176 = i8e40625a592b06d0(cx, fp.wrapping_add(40960), v5, bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v177 = v154.wrapping_add(v176);
					v179 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v171.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v180 = bic_r(v5, v179);
					v182 = i8e40625a592b06d0(cx, fp.wrapping_add(40960), v5, bsl_r(v180, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v183 = v155.wrapping_add(v182);
					v184 = any(&v5);
					if v184 {
						v187 = v153.wrapping_add(a31);
						if v184 {
							if ((v187 < 64u32)) {
								(v153, v154, v155) = (v187, v177, v183);
								continue 'l14;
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
				if v88 {
					v195 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v87) as u64 * 64)) as *const u64).read_unaligned();
					v196 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v87) as u64 * 64)) as *const u32).read_unaligned();
					v197 = 4u32.wrapping_mul(v84);
					(((v195.wrapping_add(((v196.wrapping_add(v197) as u64))) as u64)) as *mut u32).write_unaligned(v177);
					v202 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v87) as u64 * 64)) as *const u32).read_unaligned();
					(((v195.wrapping_add(((v202.wrapping_add(v197) as u64))) as u64)) as *mut u32).write_unaligned(v183);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i989b229ce01fa065(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `consolidate_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98e31d48da3f591e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i2e002c8a264f37f6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9956ea2efa0fd20d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<1>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 7] as u32);
			v38 = (words1(v13)[first(&v36) & 7] as u32);
			v39 = (words1(a2)[first(&v36) & 7] as u32);
			v40 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i999ee8489df3d9f6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<2>, a5: u64) -> R<1> {
	let mut v15: R<1>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v187: R<1>;
	'b3: {
		v15 = k;
		v189 = fla((fp as u64).wrapping_add(0), 4);
		v190 = (fp as u64).wrapping_add(0);
		v191 = a5.wrapping_sub(v190);
		v192 = add64(v189, splat64(v191 as u64));
		v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v47 = i1a9b9e697edaab4d(cx, fp.wrapping_add(14336), v15, a0, splat(v46 as u32));
		v48 = (((a2 as u64)) as *const u64).read_unaligned();
		v50 = i1a9b9e697edaab4d(cx, fp.wrapping_add(20992), v15, a0, splat(((v48 as u32)) as u32));
		v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v53 = i1a9b9e697edaab4d(cx, fp.wrapping_add(14336), v15, a0, splat(v52 as u32));
		v55 = lda_u64_o(add64(v50, splat64(328u64 as u64)), v15);
		v56 = lo::<1, 2>(v55);
		v59 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v56, splat(1u32 as u32))));
		v63 = add64(v47, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v56)), R([vdupq_n_u32(0); 1])));
		v64 = lda_u32(v63, v15);
		v66 = add_r(v59, mul_r(splat(36u32 as u32), v64));
		v67 = mul_r(splat(2u32 as u32), a3);
		v73 = lda_u32_o(add64(v47, cat_w(add_r(v66, mul_r(splat(4u32 as u32), add_r(v67, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
		{ let v = v73; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v191 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v15, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v191 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v75 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v191 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
		v76 = fla((fp as u64).wrapping_add(7936), 176);
		v77 = (l64(a0)[first(&v15) & 7] as u64);
		v79 = eq64(a0, splat64(v77 as u64));
		v80 = bic_r(v15, v79);
		v81 = (l64(v50)[first(&v15) & 7] as u64);
		v83 = eq64(v50, splat64(v81 as u64));
		v84 = bic_r(v15, v83);
		v85 = orr_r(v80, v84);
		v86 = (l64(v53)[first(&v15) & 7] as u64);
		v88 = eq64(v53, splat64(v86 as u64));
		v89 = bic_r(v15, v88);
		v90 = orr_r(v85, v89);
		v91 = any(&v90);
		if v91 {
			v93 = (fp as u64).wrapping_add(7936);
			v94 = (fp as u64).wrapping_add(26624);
			i362bd04b3f1ce505(cx, fp.wrapping_add(14336), v15, a0, v50, v53, v75, v93.wrapping_sub(v94));
			break 'b3;
		} else {
			v98 = (fp as u64).wrapping_add(7936);
			v99 = (fp as u64).wrapping_add(26624);
			i91d36479e547e3ae(cx, fp.wrapping_add(14336), v15, v77, splat64(v81 as u64), v86, v75, v98.wrapping_sub(v99));
			break 'b3;
		}
	}
	cpy(l64(a4), at((fp as u64).wrapping_add(7936), iota(0), 176), &v15, 176);
	v104 = add64(a4, splat64(176u64 as u64));
	v105 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v191 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v112 = lda_u64_o(add64(v50, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v105), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
	sta_u64(v104, v15, v112);
	v115 = add64(a4, splat64(184u64 as u64));
	v117 = lda_u32(add64(v47, splat64(388u64 as u64)), v15);
	sta_u64(v115, v15, cat_w(v117, R([vdupq_n_u32(0); 1])));
	v120 = add64(a4, splat64(192u64 as u64));
	v122 = lda_u32(add64(v47, splat64(392u64 as u64)), v15);
	sta_u64(v120, v15, cat_w(v122, R([vdupq_n_u32(0); 1])));
	v125 = add64(a4, splat64(200u64 as u64));
	v127 = lda_u32(add64(v47, splat64(396u64 as u64)), v15);
	sta_u64(v125, v15, cat_w(v127, R([vdupq_n_u32(0); 1])));
	v130 = add64(a4, splat64(208u64 as u64));
	v132 = lda_u32(add64(v47, splat64(412u64 as u64)), v15);
	sta_u64(v130, v15, cat_w(v132, R([vdupq_n_u32(0); 1])));
	v135 = add64(a4, splat64(216u64 as u64));
	v137 = lda_u32(add64(v47, splat64(416u64 as u64)), v15);
	sta_u64(v135, v15, cat_w(v137, R([vdupq_n_u32(0); 1])));
	v140 = add64(a4, splat64(224u64 as u64));
	v142 = lda_u32(add64(v47, splat64(400u64 as u64)), v15);
	sta_u64(v140, v15, cat_w(v142, R([vdupq_n_u32(0); 1])));
	v145 = add64(a4, splat64(232u64 as u64));
	v147 = lda_u32(add64(v47, splat64(404u64 as u64)), v15);
	sta_u64(v145, v15, cat_w(v147, R([vdupq_n_u32(0); 1])));
	v150 = add64(a4, splat64(240u64 as u64));
	v152 = lda_u32(add64(v47, splat64(408u64 as u64)), v15);
	sta_u64(v150, v15, cat_w(v152, R([vdupq_n_u32(0); 1])));
	v155 = add64(a4, splat64(248u64 as u64));
	v157 = lda_u32(add64(v47, splat64(420u64 as u64)), v15);
	sta_u64(v155, v15, cat_w(v157, R([vdupq_n_u32(0); 1])));
	v160 = add64(a4, splat64(256u64 as u64));
	v162 = lda_u32(add64(v47, splat64(424u64 as u64)), v15);
	sta_u64(v160, v15, cat_w(v162, R([vdupq_n_u32(0); 1])));
	v165 = add64(a4, splat64(264u64 as u64));
	v167 = lda_u32(add64(v47, splat64(428u64 as u64)), v15);
	sta_u64(v165, v15, cat_w(v167, R([vdupq_n_u32(0); 1])));
	sta_u64(add64(a4, splat64(272u64 as u64)), v15, v47);
	sta_u32(add64(a4, splat64(280u64 as u64)), v15, v56);
	sta_u32(add64(a4, splat64(284u64 as u64)), v15, a3);
	v176 = add64(a4, splat64(288u64 as u64));
	v177 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v191 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
	sta_u32(v176, v15, v177);
	v179 = lda_u32(v63, v15);
	v181 = add_r(v59, mul_r(splat(36u32 as u32), v179));
	v187 = lda_u32_o(add64(v47, cat_w(add_r(v181, mul_r(splat(4u32 as u32), add_r(v67, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v15);
	return v187;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99bab3dc74ec9d73(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: u32;
	let mut v179: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v7, v61);
	v63 = bic_r(v7, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v63, v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					(v84, v85, v86) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v63, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v63, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v63, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v63, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v147 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v147 as u64) as *mut u8, 176);
								v149 = (fp as u64).wrapping_add(34816);
								v150 = (fp as u64).wrapping_add(66560);
								i1a24eaf414c40895(cx, fp.wrapping_add(46592), v116, v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v85);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = i3da52405010071fc(cx, fp.wrapping_add(46592), v116, v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(43776);
								v161 = (fp as u64).wrapping_add(49664);
								i7e58f0dc5a9ddae0(cx, fp.wrapping_add(46592), v116, v158, v159, v160.wrapping_sub(v161));
								v165 = (((v160.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v166 = bsl_r(v116, splat(v165 as u32), v86);
								v167 = (((v156 as u64)) as *const u32).read_unaligned();
								v168 = i3da52405010071fc(cx, fp.wrapping_add(46592), v116, v147, v167);
								v169 = v165;
								(v172, v173, v174) = (v169, v155, v166);
								break 'b25;
							} else {
								(v172, v173, v174) = (v45, v85, v86);
								break 'b25;
							}
						}
						v176 = (words1(bsl_r(v138, splat(0u32 as u32), splat(v172 as u32)))[first(&v63) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v63, v93, v176);
						if v64 {
							v179 = v84.wrapping_add(1u32);
							if v64 {
								if ((v179 < v48)) {
									(v84, v85, v86) = (v179, v173, v174);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99d9a7297a60b145(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ia710e6fba233d645(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

