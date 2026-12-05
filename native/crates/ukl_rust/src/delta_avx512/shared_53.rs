//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `phase_segments`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6e45ecde77ee306(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v137: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v29);
			v45 = i8f354c939049b626(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(204u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v94);
									v115 = i8f354c939049b626(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v100);
						v129 = i27973287a512b649(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v137 = bsl_r(v132, add_r(v72, splat(1u32 as u32)), v72);
							(v71, v72, v73) = (v132, v137, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v140 = lda_u64(a1, v81);
					{ let a = l64(add64(v140, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v145 = lda_u64(a1, v66);
			v147 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v151 = add64(v145, cat_w(add_r(v147, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
			v152 = v77;
			v153 = bic_r(v66, v152);
			v154 = v78;
			v155 = bic_r(v153, v154);
			sta_u32(v151, v66, bsl_r(v153, bsl_r(v155, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `blooms_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id71bf637ff8772eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7833793323fe525(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	v1 = k;
	v7 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7862421968d3993(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v258: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v229: R<1>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v321: bool;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v375: bool;
	let mut v306: R<1>;
	let mut v348: u32;
	let mut v349: bool;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v419: bool;
	let mut v315: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<1>;
	let mut v396: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v370: R<1>;
	let mut v406: R<1>;
	let mut v454: u32;
	let mut v455: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v479: bool;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v626: bool;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v596: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v489: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: u32;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v662: R<1>;
	let mut v663: u64;
	let mut v664: u32;
	let mut v665: R<2>;
	let mut v667: u64;
	let mut v668: u32;
	let mut v669: u32;
	let mut v670: R<2>;
	let mut v672: u64;
	let mut v674: u64;
	let mut v675: i64;
	let mut v676: R<2>;
	let mut v678: i32;
	let mut v679: u32;
	let mut v681: u32;
	let mut v684: i64;
	let mut v685: R<2>;
	let mut v687: u32;
	let mut v688: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: bool;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v713: u32;
	let mut v714: bool;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v1076: u64;
	let mut v1078: u32;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: bool;
	let mut v592: R<1>;
	let mut v541: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v744: bool;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v1086: u64;
	let mut v552: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: bool;
	let mut v1034: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v766: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: u32;
	let mut v577: u32;
	let mut v578: u32;
	let mut v579: bool;
	let mut v580: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v588: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v810: R<1>;
	let mut v812: R<2>;
	let mut v813: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v1030: R<1>;
	let mut v819: bool;
	let mut v844: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: bool;
	let mut v821: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v860: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v836: R<2>;
	let mut v837: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v871: R<1>;
	let mut v875: R<1>;
	let mut v877: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v892: R<1>;
	let mut v894: R<1>;
	let mut v899: bool;
	let mut v953: bool;
	let mut v903: R<1>;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: bool;
	let mut v901: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: bool;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v914: u32;
	let mut v915: u32;
	let mut v916: bool;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v985: R<1>;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v942: R<1>;
	let mut v944: R<1>;
	let mut v997: R<1>;
	let mut v998: u32;
	let mut v999: u32;
	let mut v1000: bool;
	let mut v1001: R<1>;
	let mut v1004: R<1>;
	let mut v1021: R<1>;
	let mut v1023: R<2>;
	let mut v1024: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1008: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1018: R<1>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 1]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(16u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				v161 = (cx.fp as u64).wrapping_add(19968);
				v162 = (cx.fp as u64).wrapping_add(26624);
				ie33d8259c906257b(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				core::ptr::copy((v162 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
				v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
				v170 = i919b7b49f0d2bc2e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v177 = v169.wrapping_add(504u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				(v181, v182, v183) = (v157, splat(0u32 as u32), splat(v58 as u32));
				'l13: loop {
					'b18: {
						v184 = any(&v181);
						if v184 {
							v187 = clt_r(v182, splat(v170 as u32));
							v188 = and_r(v181, v187);
							v189 = any(&v188);
							if v189 {
								'b25: {
									v193 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v182));
									v196 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v193), 1);
									v197 = add_r(v193, splat(4u32 as u32));
									v200 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v197), 1);
									v201 = add_r(v193, splat(12u32 as u32));
									v204 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v201), 1);
									v205 = ceq_r(v204, splat(0u32 as u32));
									v208 = and_r(v205, cgt_r(v200, splat(0u32 as u32)));
									v209 = and_r(v188, v208);
									v210 = any(&v209);
									if v210 {
										'b29: {
											v214 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v196));
											v217 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v214), 1);
											v218 = add_r(v217, splat(20u32 as u32));
											v221 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v218), 1);
											v222 = cne_r(v221, splat(0u32 as u32));
											v223 = v222;
											v224 = and_r(v209, v223);
											v225 = any(&v224);
											if v225 {
												v242 = (words1(v217)[first(&v224) & 15] as u32);
												v243 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v169, v242);
												v244 = bsl_r(v224, splat(if v243 { u32::MAX } else { 0 }), v222);
												v247 = v244;
												break 'b29;
											} else {
												v247 = v222;
												break 'b29;
											}
										}
										v248 = bsl_r(v209, v247, splat(if false { u32::MAX } else { 0 }));
										v228 = v248;
										break 'b25;
									} else {
										v228 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v229 = add_r(v193, splat(8u32 as u32));
								v231 = add64(splat64(v169 as u64), cat_w(v229, R([vdupq_n_u32(0); 1])));
								v232 = v228;
								v233 = and_r(v188, v232);
								v234 = bic_r(v188, v232);
								v236 = bsl_r(v234, splat(0u32 as u32), bsl_r(v233, splat(1u32 as u32), v183));
								v237 = (words1(v236)[first(&v188) & 15] as u32);
								{ let i = words1(v229); stj_u32(v188, splat(v237 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v239 = bic_r(v188, v156);
								v240 = any(&v239);
								if v240 {
									v251 = bsl_r(v239, add_r(v182, splat(1u32 as u32)), v182);
									(v181, v182, v183) = (v239, v251, v236);
									continue 'l13;
								} else {
									(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b18;
								}
							} else {
								(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b18;
							}
						} else {
							(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v258 = any(&v254);
							if v258 {
								v261 = clt_r(v255, splat(v170 as u32));
								v262 = and_r(v254, v261);
								v263 = any(&v262);
								if v263 {
									'b36: {
										v267 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v255));
										v268 = add_r(v267, splat(8u32 as u32));
										v270 = add64(splat64(v169 as u64), cat_w(v268, R([vdupq_n_u32(0); 1])));
										v271 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v262, v268), 1);
										v273 = cne_r(and_r(v271, splat(1u32 as u32)), splat(0u32 as u32));
										v274 = v273;
										v275 = and_r(v262, v274);
										v276 = any(&v275);
										if v276 {
											v281 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v267), 1);
											v283 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v281));
											v286 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v283), 1);
											v287 = add_r(v286, splat(8u32 as u32));
											v290 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v287), 1);
											v291 = bsl_r(v275, v290, v256);
											v292 = (words1(v291)[first(&v275) & 15] as u32);
											v293 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v275, v169, v170, v176, v292, v292);
											v294 = bsl_r(v275, splat(if v293 { u32::MAX } else { 0 }), v257);
											v295 = v293;
											v296 = bsl_r(v275, splat(if v295 { u32::MAX } else { 0 }), v273);
											(v299, v300, v301) = (v296, v291, v294);
											break 'b36;
										} else {
											(v299, v300, v301) = (v273, v256, v257);
											break 'b36;
										}
									}
									'b46: {
										v302 = v299;
										v303 = and_r(v262, v302);
										v304 = any(&v303);
										if v304 {
											v306 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v303, v268), 1);
											{ let i = words1(v268); stj_u32(v303, orr_r(v306, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v311 = bic_r(v262, v156);
									v312 = any(&v311);
									if v312 {
										v315 = bsl_r(v311, add_r(v255, splat(1u32 as u32)), v255);
										(v254, v255, v256, v257) = (v311, v315, v300, v301);
										continue 'l18;
									} else {
										(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v321 = any(&v318);
								if v321 {
									v324 = clt_r(v319, splat(v170 as u32));
									v325 = and_r(v318, v324);
									v326 = any(&v325);
									if v326 {
										'b47: {
											v330 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v319));
											v331 = add_r(v330, splat(12u32 as u32));
											v334 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v325, v331), 1);
											v335 = ceq_r(v334, splat(0u32 as u32));
											v336 = v335;
											v337 = and_r(v325, v336);
											v338 = add_r(v330, splat(4u32 as u32));
											v341 = ld_u32(base_on(&v337, 0u64.wrapping_add((v169 as u64))), ix_on(v337, v338), 1);
											v344 = bsl_r(v325, and_r(v335, cgt_r(v341, splat(0u32 as u32))), v320);
											v345 = (words1(v344)[first(&v325) & 15] != 0);
											if v345 {
												v348 = (words1(v319)[first(&v325) & 15] as u32);
												v349 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v325, v169, v170, v176, v348);
												v350 = bsl_r(v325, splat(if v349 { u32::MAX } else { 0 }), splat(if v345 { u32::MAX } else { 0 }));
												v353 = v350;
												break 'b47;
											} else {
												v353 = splat(if v345 { u32::MAX } else { 0 });
												break 'b47;
											}
										}
										'b59: {
											v354 = v353;
											v355 = and_r(v325, v354);
											v356 = any(&v355);
											if v356 {
												v358 = add_r(v330, splat(8u32 as u32));
												v360 = add64(splat64(v169 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
												v361 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v355, v358), 1);
												{ let i = words1(v358); stj_u32(v355, orr_r(v361, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v366 = bic_r(v325, v156);
										v367 = any(&v366);
										if v367 {
											v370 = bsl_r(v366, add_r(v319, splat(1u32 as u32)), v319);
											(v318, v319, v320) = (v366, v370, v344);
											continue 'l28;
										} else {
											(v373, v374) = (v157, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v373, v374) = (v157, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v373, v374) = (v157, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v375 = any(&v373);
									if v375 {
										v378 = clt_r(v374, splat(v170 as u32));
										v379 = and_r(v373, v378);
										v380 = any(&v379);
										if v380 {
											'b60: {
												v384 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v374));
												v385 = add_r(v384, splat(8u32 as u32));
												v388 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v379, v385), 1);
												v391 = cne_r(and_r(v388, splat(8u32 as u32)), splat(0u32 as u32));
												v392 = and_r(v379, v391);
												v393 = any(&v392);
												if v393 {
													v396 = add_r(v384, splat(12u32 as u32));
													{ let i = words1(v396); stj_u32(v392, splat(9u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v402 = bic_r(v379, v156);
											v403 = any(&v402);
											if v403 {
												v406 = bsl_r(v402, add_r(v374, splat(1u32 as u32)), v374);
												(v373, v374) = (v402, v406);
												continue 'l39;
											} else {
												(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v419 = any(&v409);
										if v419 {
											v428 = clt_r(v410, splat(v170 as u32));
											v429 = and_r(v409, v428);
											v430 = any(&v429);
											if v430 {
												'b73: {
													v434 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v410));
													v437 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v434), 1);
													v438 = add_r(v434, splat(4u32 as u32));
													v441 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v438), 1);
													v442 = add_r(v434, splat(12u32 as u32));
													v445 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v442), 1);
													v447 = cne_r(v445, splat(0u32 as u32));
													v448 = and_r(v429, v447);
													v449 = bic_r(v429, v448);
													v450 = bic_r(v449, v156);
													v451 = any(&v450);
													if v451 {
														v454 = (words1(v410)[first(&v450) & 15] as u32);
														v455 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v450, v169, v170, v176, v454);
														(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v450, splat(0u32 as u32), v411, v412, v413, v414, v415, v416, v417, v418);
														'l72: loop {
															v479 = any(&v469);
															if v479 {
																v482 = clt_r(v470, v441);
																v483 = and_r(v469, v482);
																v484 = any(&v483);
																if v484 {
																	'b98: {
																		'b94: {
																			v489 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), add_r(v437, v470)));
																			v492 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v489), 1);
																			v493 = add_r(v492, splat(20u32 as u32));
																			v496 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v493), 1);
																			v498 = ceq_r(v496, splat(0u32 as u32));
																			v499 = and_r(v483, v498);
																			v500 = bsl_r(v499, splat(0u32 as u32), v471);
																			v501 = bic_r(v483, v499);
																			v503 = ceq_r(v496, splat(2u32 as u32));
																			v504 = and_r(v501, v503);
																			v505 = bsl_r(v504, splat(3u32 as u32), v500);
																			v506 = orr_r(v499, v504);
																			v507 = bic_r(v501, v506);
																			v508 = add_r(v492, splat(16u32 as u32));
																			v511 = ld_u32(base_on(&v507, 0u64.wrapping_add((v169 as u64))), ix_on(v507, v508), 1);
																			v513 = ceq_r(v511, splat(4294967295u32 as u32));
																			v514 = and_r(v507, v513);
																			v515 = bic_r(v507, v513);
																			v517 = bsl_r(v515, splat(2u32 as u32), bsl_r(v514, splat(1u32 as u32), v472));
																			v518 = bsl_r(v507, v517, v505);
																			v519 = (words1(v518)[first(&v483) & 15] as u32);
																			if v455 {
																				if ((v519 == 3u32)) {
																					(v528, v529, v530, v531, v532, v533) = (v473, v474, v475, v476, v477, v478);
																					break 'b98;
																				} else {
																					break 'b94;
																				}
																			} else {
																				break 'b94;
																			}
																		}
																		if v484 {
																			'b112: {
																				if ((v519 == 0u32)) {
																					v541 = bsl_r(v483, add_r(v473, splat(1u32 as u32)), v473);
																					(v545, v546, v547, v548) = (v541, v474, v475, v476);
																					break 'b112;
																				} else {
																					if ((v519 == 1u32)) {
																						v552 = bsl_r(v483, add_r(v474, splat(1u32 as u32)), v474);
																						(v545, v546, v547, v548) = (v473, v552, v475, v476);
																						break 'b112;
																					} else {
																						if ((v519 == 2u32)) {
																							v557 = bsl_r(v483, add_r(v475, splat(1u32 as u32)), v475);
																							(v545, v546, v547, v548) = (v473, v474, v557, v476);
																							break 'b112;
																						} else {
																							v560 = bsl_r(v483, add_r(v476, splat(1u32 as u32)), v476);
																							(v545, v546, v547, v548) = (v473, v474, v475, v560);
																							break 'b112;
																						}
																					}
																				}
																			}
																			if ((v519 == 2u32)) {
																				'b129: {
																					v563 = add_r(add_r(v492, splat(48u32 as u32)), splat(4u32 as u32));
																					v566 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v563), 1);
																					v567 = add_r(v492, splat(8u32 as u32));
																					v570 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v567), 1);
																					v571 = ceq_r(v566, v570);
																					v572 = v571;
																					v573 = bic_r(v483, v572);
																					v574 = any(&v573);
																					if v574 {
																						v577 = (words1(v566)[first(&v573) & 15] as u32);
																						v578 = (words1(v570)[first(&v573) & 15] as u32);
																						v579 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v573, v169, v170, v176, v577, v578);
																						v580 = bsl_r(v573, splat(if v579 { u32::MAX } else { 0 }), v571);
																						v583 = v580;
																						break 'b129;
																					} else {
																						v583 = v571;
																						break 'b129;
																					}
																				}
																				v584 = bsl_r(v483, v583, v477);
																				v585 = (words1(v584)[first(&v483) & 15] != 0);
																				if v585 {
																					v588 = bsl_r(v483, add_r(v478, splat(1u32 as u32)), v478);
																					(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v584, v588);
																					break 'b98;
																				} else {
																					(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v584, v478);
																					break 'b98;
																				}
																			} else {
																				(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v477, v478);
																				break 'b98;
																			}
																		} else {
																			(v528, v529, v530, v531, v532, v533) = (v473, v474, v475, v476, v477, v478);
																			break 'b98;
																		}
																	}
																	v534 = bic_r(v483, v156);
																	v535 = any(&v534);
																	if v535 {
																		v592 = bsl_r(v534, add_r(v470, splat(1u32 as u32)), v470);
																		(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v534, v592, v518, v517, v528, v529, v530, v531, v532, v533);
																		continue 'l72;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465) = (v518, v517, v528, v529, v530, v531, v532, v533);
																		break 'b73;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465) = (v471, v472, v473, v474, v475, v476, v477, v478);
																	break 'b73;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465) = (v471, v472, v473, v474, v475, v476, v477, v478);
																break 'b73;
															}
														}
													} else {
														(v458, v459, v460, v461, v462, v463, v464, v465) = (v411, v412, v413, v414, v415, v416, v417, v418);
														break 'b73;
													}
												}
												v466 = bic_r(v429, v156);
												v467 = any(&v466);
												if v467 {
													v596 = bsl_r(v466, add_r(v410, splat(1u32 as u32)), v410);
													(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v466, v596, v458, v459, v460, v461, v462, v463, v464, v465);
													continue 'l50;
												} else {
													(v421, v422, v423, v424, v425) = (v460, v461, v462, v465, v463);
													break 'b63;
												}
											} else {
												(v421, v422, v423, v424, v425) = (v413, v414, v415, v418, v416);
												break 'b63;
											}
										} else {
											(v421, v422, v423, v424, v425) = (v413, v414, v415, v418, v416);
											break 'b63;
										}
									}
									if v158 {
										v600 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v421));
										v602 = add_r(v600, mul_r(splat(4u32 as u32), v422));
										v604 = add_r(v602, mul_r(splat(4u32 as u32), v423));
										(v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625) = (v157, splat(0u32 as u32), splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32), v424, splat(0u32 as u32), splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v626 = any(&v607);
												if v626 {
													v637 = clt_r(v608, splat(v170 as u32));
													v638 = and_r(v607, v637);
													v639 = any(&v638);
													if v639 {
														'b95: {
															v643 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v608));
															v646 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v643), 1);
															v647 = add_r(v643, splat(4u32 as u32));
															v650 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v647), 1);
															v651 = add_r(v643, splat(12u32 as u32));
															v654 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v651), 1);
															v656 = cne_r(v654, splat(0u32 as u32));
															v657 = and_r(v638, v656);
															v658 = any(&v657);
															if v658 {
																v662 = bsl_r(v657, add_r(v609, splat(1u32 as u32)), v609);
																v663 = (cx.fp as u64).wrapping_add(20144);
																v664 = (((v663 as u64)) as *const u32).read_unaligned();
																v665 = fla((cx.fp as u64).wrapping_add(45568), 176);
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 16], &v657, 176);
																v667 = (l64(v665)[first(&v657) & 15] as u64);
																v668 = (words1(v608)[first(&v657) & 15] as u32);
																v669 = i927c4edd14d4b56a(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v664, v668);
																v670 = fla((cx.fp as u64).wrapping_add(51968), 80);
																i2a6b26f4b294c44c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v669);
																v672 = (cx.fp as u64).wrapping_add(64000);
																cpy(at((cx.fp as u64).wrapping_add(51968), iota(0), 80), [(v672 as u64); 16], &v657, 80);
																v674 = (l64(v670)[first(&v657) & 15] as u64);
																v675 = ib7385069d3c6e66c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v674, v668, 0u32);
																v676 = bsl_w(v657, splat64(v675 as u64), v610);
																v678 = (words1((lo::<1, 2>(v676)))[first(&v657) & 15] as i32);
																v679 = (((v663 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 16], &v657, 176);
																v681 = i927c4edd14d4b56a(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v679, v668);
																i2a6b26f4b294c44c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v681);
																cpy(at((cx.fp as u64).wrapping_add(51968), iota(0), 80), [(v672 as u64); 16], &v657, 80);
																v684 = ib7385069d3c6e66c(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v674, v668, 1u32);
																v685 = bsl_w(v657, splat64(v684 as u64), v611);
																v687 = (words1((lo::<1, 2>(v685)))[first(&v657) & 15] as u32);
																v688 = ceq_r(v612, splat(0u32 as u32));
																v690 = orr_r(v688, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v678 as u32).0[r]), vreinterpretq_s32_u32(v613.0[r])))));
																v691 = ceq_r(splat(v678 as u32), v613);
																v695 = orr_r(v690, and_r(v691, clt_r(splat(v687 as u32), v614)));
																v696 = and_r(v657, v695);
																v697 = bsl_r(v696, splat(v678 as u32), v613);
																v698 = bsl_r(v696, splat(v687 as u32), v614);
																v699 = bsl_r(v696, v654, v612);
																(v702, v703, v704, v705, v706, v707, v708) = (v657, v662, v676, v685, v699, v697, v698);
																break 'b95;
															} else {
																(v702, v703, v704, v705, v706, v707, v708) = (v60, v609, v610, v611, v612, v613, v614);
																break 'b95;
															}
														}
														'b109: {
															v709 = bic_r(v638, v702);
															v710 = bic_r(v709, v156);
															v711 = any(&v710);
															if v711 {
																v713 = (words1(v608)[first(&v710) & 15] as u32);
																v714 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v710, v169, v170, v176, v713);
																(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v710, splat(0u32 as u32), v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625);
																'l108: loop {
																	v744 = any(&v731);
																	if v744 {
																		v747 = clt_r(v732, v650);
																		v748 = and_r(v731, v747);
																		v749 = any(&v748);
																		if v749 {
																			'b135: {
																				'b132: {
																					v752 = add_r(v646, v732);
																					v754 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v752));
																					v757 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v754), 1);
																					v758 = add_r(v757, splat(24u32 as u32));
																					v761 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v758), 1);
																					v762 = add_r(v757, splat(48u32 as u32));
																					v763 = add_r(v757, splat(20u32 as u32));
																					v766 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v763), 1);
																					v768 = ceq_r(v766, splat(0u32 as u32));
																					v769 = and_r(v748, v768);
																					v770 = bsl_r(v769, splat(0u32 as u32), v733);
																					v771 = bic_r(v748, v769);
																					v773 = ceq_r(v766, splat(2u32 as u32));
																					v774 = and_r(v771, v773);
																					v775 = bsl_r(v774, splat(3u32 as u32), v770);
																					v776 = orr_r(v769, v774);
																					v777 = bic_r(v771, v776);
																					v778 = add_r(v757, splat(16u32 as u32));
																					v781 = ld_u32(base_on(&v777, 0u64.wrapping_add((v169 as u64))), ix_on(v777, v778), 1);
																					v783 = ceq_r(v781, splat(4294967295u32 as u32));
																					v784 = and_r(v777, v783);
																					v785 = bic_r(v777, v783);
																					v787 = bsl_r(v785, splat(2u32 as u32), bsl_r(v784, splat(1u32 as u32), v734));
																					v788 = bsl_r(v777, v787, v775);
																					v789 = (words1(v788)[first(&v748) & 15] as u32);
																					if v714 {
																						if ((v789 == 3u32)) {
																							(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v735, v736, v737, v738, v739, v740, v741, v742, v743);
																							break 'b135;
																						} else {
																							break 'b132;
																						}
																					} else {
																						break 'b132;
																					}
																				}
																				if v749 {
																					v810 = add_r(v757, splat(8u32 as u32));
																					v812 = add64(splat64(v169 as u64), cat_w(v810, R([vdupq_n_u32(0); 1])));
																					v813 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v810), 1);
																					(v816, v817, v818) = (v748, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l140: loop {
																						'b145: {
																							v819 = any(&v816);
																							if v819 {
																								v844 = clt_r(v817, splat(8u32 as u32));
																								v847 = and_r(v844, ceq_r(v818, splat(4294967295u32 as u32)));
																								v848 = and_r(v816, v847);
																								v849 = any(&v848);
																								if v849 {
																									v852 = cne_r(v813, splat(0u32 as u32));
																									v853 = v852;
																									v854 = and_r(v848, v853);
																									v857 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v817)));
																									v860 = ld_u32(base_on(&v854, 0u64.wrapping_add((v169 as u64))), ix_on(v854, v857), 1);
																									v863 = and_r(v852, ceq_r(v860, v813));
																									v864 = and_r(v848, v863);
																									v865 = bsl_r(v864, v817, v818);
																									v866 = bic_r(v848, v156);
																									v867 = any(&v866);
																									if v867 {
																										v871 = bsl_r(v866, add_r(v817, splat(1u32 as u32)), v817);
																										(v816, v817, v818) = (v866, v871, v865);
																										continue 'l140;
																									} else {
																										v821 = v865;
																										break 'b145;
																									}
																								} else {
																									v821 = v818;
																									break 'b145;
																								}
																							} else {
																								v821 = v818;
																								break 'b145;
																							}
																						}
																						'b150: {
																							v822 = bic_r(v748, v156);
																							v823 = add_r(v757, splat(44u32 as u32));
																							{ let i = words1(v823); stj_u32(v822, v821, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v827 = ceq_r(v821, splat(4294967295u32 as u32));
																							v828 = (v789 == 0u32);
																							v830 = and_r(v827, splat(if v828 { u32::MAX } else { 0 }));
																							v831 = and_r(v822, v830);
																							v833 = bsl_r(v831, add_r(v735, splat(1u32 as u32)), v735);
																							v834 = add_r(v757, splat(28u32 as u32));
																							v836 = add64(splat64(v169 as u64), cat_w(v834, R([vdupq_n_u32(0); 1])));
																							v837 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v834), 1);
																							v839 = cgt_r(v837, v736);
																							v840 = and_r(v822, v839);
																							v841 = ld_u32(base_on(&v840, 0u64.wrapping_add((v169 as u64))), ix_on(v840, v834), 1);
																							v842 = bsl_r(v840, v841, v736);
																							if v828 {
																								v875 = bsl_r(v822, add_r(v737, splat(1u32 as u32)), v737);
																								v877 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v737));
																								{ let i = words1(v877); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v884, v885, v886, v887, v888, v889) = (v875, v738, v739, v740, v741, v742);
																								break 'b150;
																							} else {
																								if ((v789 == 1u32)) {
																									v892 = bsl_r(v822, add_r(v738, splat(1u32 as u32)), v738);
																									v894 = add_r(v600, mul_r(splat(4u32 as u32), v738));
																									{ let i = words1(v894); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v884, v885, v886, v887, v888, v889) = (v737, v892, v739, v740, v741, v742);
																									break 'b150;
																								} else {
																									'b160: {
																										v899 = (v789 == 2u32);
																										if v899 {
																											'b164: {
																												v903 = add_r(v762, splat(4u32 as u32));
																												v906 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v903), 1);
																												v907 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v810), 1);
																												v908 = ceq_r(v906, v907);
																												v909 = v908;
																												v910 = bic_r(v822, v909);
																												v911 = any(&v910);
																												if v911 {
																													v914 = (words1(v906)[first(&v910) & 15] as u32);
																													v915 = (words1(v907)[first(&v910) & 15] as u32);
																													v916 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v910, v169, v170, v176, v914, v915);
																													v917 = bsl_r(v910, splat(if v916 { u32::MAX } else { 0 }), v908);
																													v920 = v917;
																													break 'b164;
																												} else {
																													v920 = v908;
																													break 'b164;
																												}
																											}
																											v921 = bsl_r(v822, v920, v739);
																											v922 = (words1(v921)[first(&v822) & 15] != 0);
																											if v922 {
																												v925 = bsl_r(v822, add_r(v740, splat(1u32 as u32)), v740);
																												v927 = add_r(v602, mul_r(splat(4u32 as u32), v740));
																												{ let i = words1(v927); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v884, v885, v886, v887, v888, v889) = (v737, v738, v921, v925, v741, v742);
																												break 'b150;
																											} else {
																												v901 = v921;
																												break 'b160;
																											}
																										} else {
																											v901 = v739;
																											break 'b160;
																										}
																									}
																									if v899 {
																										v934 = bsl_r(v822, add_r(v741, splat(1u32 as u32)), v741);
																										v936 = add_r(v602, mul_r(splat(4u32 as u32), v741));
																										{ let i = words1(v936); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v884, v885, v886, v887, v888, v889) = (v737, v738, v901, v740, v934, v742);
																										break 'b150;
																									} else {
																										v942 = bsl_r(v822, add_r(v742, splat(1u32 as u32)), v742);
																										v944 = add_r(v604, mul_r(splat(4u32 as u32), v742));
																										{ let i = words1(v944); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v884, v885, v886, v887, v888, v889) = (v737, v738, v901, v740, v741, v942);
																										break 'b150;
																									}
																								}
																							}
																						}
																						(v949, v950, v951, v952) = (v822, splat(0u32 as u32), v762, v743);
																						'l153: loop {
																							'b163: {
																								v953 = any(&v949);
																								if v953 {
																									v959 = clt_r(v950, v761);
																									v960 = and_r(v949, v959);
																									v961 = any(&v960);
																									if v961 {
																										'b173: {
																											v966 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v951), 1);
																											v967 = add_r(v951, splat(4u32 as u32));
																											v970 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v967), 1);
																											v971 = add_r(v951, splat(8u32 as u32));
																											v974 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v971), 1);
																											v975 = add_r(v951, splat(12u32 as u32));
																											v978 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v975), 1);
																											v979 = add_r(v951, splat(28u32 as u32));
																											v982 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v979), 1);
																											v983 = cne_r(v966, splat(5u32 as u32));
																											v985 = and_r(v983, cne_r(v966, splat(7u32 as u32)));
																											v988 = and_r(v985, ceq_r(and_r(v978, splat(255u32 as u32)), splat(255u32 as u32)));
																											v990 = and_r(v988, cne_r(v982, splat(0u32 as u32)));
																											v991 = v990;
																											v992 = and_r(v960, v991);
																											v993 = any(&v992);
																											if v993 {
																												v997 = orr_r(v974, R(core::array::from_fn(|r| vshlq_u32(v982.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v998 = (words1(v970)[first(&v992) & 15] as u32);
																												v999 = (words1(v997)[first(&v992) & 15] as u32);
																												v1000 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v992, v169, v172, v174, v998, v999);
																												v1001 = bsl_r(v992, splat(if v1000 { u32::MAX } else { 0 }), v990);
																												v1004 = v1001;
																												break 'b173;
																											} else {
																												v1004 = v990;
																												break 'b173;
																											}
																										}
																										v1005 = v1004;
																										v1006 = and_r(v960, v1005);
																										v1008 = bsl_r(v1006, add_r(v952, splat(1u32 as u32)), v952);
																										v1013 = bsl_r(v960, add_r(v951, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v974)))), v951);
																										v1014 = bic_r(v960, v156);
																										v1015 = any(&v1014);
																										if v1015 {
																											v1018 = bsl_r(v1014, add_r(v950, splat(1u32 as u32)), v950);
																											(v949, v950, v951, v952) = (v1014, v1018, v1013, v1008);
																											continue 'l153;
																										} else {
																											(v955, v956) = (v1013, v1008);
																											break 'b163;
																										}
																									} else {
																										(v955, v956) = (v951, v952);
																										break 'b163;
																									}
																								} else {
																									(v955, v956) = (v951, v952);
																									break 'b163;
																								}
																							}
																							if v714 {
																								v1021 = add_r(v955, splat(12u32 as u32));
																								v1023 = add64(splat64(v169 as u64), cat_w(v1021, R([vdupq_n_u32(0); 1])));
																								v1024 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v1021), 1);
																								{ let i = words1(v1021); stj_u32(v822, orr_r(v1024, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v833, v842, v884, v885, v886, v887, v888, v889, v956);
																								break 'b135;
																							} else {
																								(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v833, v842, v884, v885, v886, v887, v888, v889, v956);
																								break 'b135;
																							}
																						}
																					}
																				} else {
																					(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v735, v736, v737, v738, v739, v740, v741, v742, v743);
																					break 'b135;
																				}
																			}
																			v807 = bic_r(v748, v156);
																			v808 = any(&v807);
																			if v808 {
																				v1030 = bsl_r(v807, add_r(v732, splat(1u32 as u32)), v732);
																				(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v807, v1030, v788, v787, v798, v799, v800, v801, v802, v803, v804, v805, v806);
																				continue 'l108;
																			} else {
																				(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v788, v787, v798, v799, v800, v801, v802, v803, v804, v805, v806);
																				break 'b109;
																			}
																		} else {
																			(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																			break 'b109;
																		}
																	} else {
																		(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																		break 'b109;
																	}
																}
															} else {
																(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625);
																break 'b109;
															}
														}
														v728 = bic_r(v638, v156);
														v729 = any(&v728);
														if v729 {
															v1034 = bsl_r(v728, add_r(v608, splat(1u32 as u32)), v608);
															(v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625) = (v728, v1034, v703, v704, v705, v706, v707, v708, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
															continue 'l74;
														} else {
															(v628, v629, v630, v631, v632, v633, v634) = (v727, v703, v720, v719, v706, v707, v708);
															break 'b85;
														}
													} else {
														(v628, v629, v630, v631, v632, v633, v634) = (v625, v609, v618, v617, v612, v613, v614);
														break 'b85;
													}
												} else {
													(v628, v629, v630, v631, v632, v633, v634) = (v625, v609, v618, v617, v612, v613, v614);
													break 'b85;
												}
											}
											if v158 {
												'b103: {
													(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v628)[last(&v157)] as u32));
													(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v629)[last(&v157)] as u32));
													(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v630)[last(&v157)] as u32));
													(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v157)] as u32));
													(((v177 as u64)) as *mut u32).write_unaligned(v178);
													(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v422)[last(&v157)] as u32));
													(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v600)[last(&v157)] as u32));
													(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v423)[last(&v157)] as u32));
													(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v602)[last(&v157)] as u32));
													(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v425)[last(&v157)] as u32));
													(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v604)[last(&v157)] as u32));
													(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v631)[last(&v157)] as u32));
													(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v424)[last(&v157)] as u32));
													v1063 = cne_r(v632, splat(0u32 as u32));
													v1064 = and_r(v157, v1063);
													v1065 = any(&v1064);
													if v1065 {
														(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v632)[last(&v1064)] as u32));
														(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v633)[last(&v1064)] as i32));
														(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v634)[last(&v1064)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1076 = v119.wrapping_add(408u64);
												v1078 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1076 as u64)) as *mut u32).write_unaligned(v1078.wrapping_sub(320u32));
												v1082 = cne_r(v629, splat(0u32 as u32));
												v1083 = and_r(v157, v1082);
												v1084 = any(&v1083);
												if v1084 {
													v1086 = v119.wrapping_add(360u64);
													(((v1086 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v632))[last(&v1083)] as u32));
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

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id78d84e64eec7a2d(cx: Cx) {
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
	i84e8d998f599864e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7d9791b7ee6ba8a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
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
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: u32;
	let mut v114: u64;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	v4 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v4, v82);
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
		v93 = and_r(v4, v92);
		v94 = bic_r(v4, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v107 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i883b7a044578fc2e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v61, v64);
			v109 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v94, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v94, 144);
			v113 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v114 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v47, v113);
			v115 = i4946b475a37ed503(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106);
			v116 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v118 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v94) as u64 * 144)) as *const u32).read_unaligned();
			v119 = ib62b4a2553d0dbd2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v94, v106, v118, v75);
			v121 = add_r(v115, mul_r(splat(4u32 as u32), v119));
			v123 = add64(splat64(v114 as u64), cat_w(v121, R([vdupq_n_u32(0); 1])));
			v124 = fla((cx.fp as u64).wrapping_add(20012), 144);
			v125 = ld_u32(((cx.fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
			{ let i = words1(v121); stj_u32(v94, add_r(v125, v75), |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7dac14bc8fdb91e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v68: R<1>;
	let mut v76: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v290: bool;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v318: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v378: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: i64;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: bool;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v455: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v49 = cne_r(and_r(v46, splat(65535u32 as u32)), splat(21u32 as u32));
		v50 = and_r(v1, v49);
		v51 = any(&v50);
		if v51 {
			sta_u32(a3, v50, a2);
			(v56, v57) = (v50, 4u32);
			break 'b3;
		} else {
			(v56, v57) = (v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v58 = bic_r(v1, v56);
		v59 = any(&v58);
		if v59 {
			v61 = add64(a0, splat64(8u64 as u64));
			v62 = lda_u64(v61, v58);
			v63 = add64(a0, splat64(32u64 as u64));
			v64 = lda_u64(v61, v58);
			v65 = i8d40a63cef348363(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v58, v62, v63, v64, a2);
			(v70, v71, v72, v73, v74, v75) = (v58, v65, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v70);
					if v76 {
						v86 = cne_r(v71, splat(4294967295u32 as u32));
						v87 = and_r(v70, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v87, a0, v71);
							v95 = bsl_r(v87, R(core::array::from_fn(|r| vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v72);
							v97 = ceq_r(v95, splat(26u32 as u32));
							v98 = and_r(v87, v97);
							v100 = ceq_r(v73, splat(0u32 as u32));
							v101 = and_r(v98, v100);
							v102 = bic_r(v98, v100);
							v104 = bsl_r(v102, v75, bsl_r(v101, v71, v74));
							v105 = bsl_r(v98, v104, v75);
							v107 = bsl_r(v98, add_r(v73, splat(1u32 as u32)), v73);
							v108 = bic_r(v87, v56);
							v109 = any(&v108);
							if v109 {
								v112 = ifdde37bc85738160(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v108, a0, a2, v71);
								v113 = bsl_r(v108, v112, v71);
								(v70, v71, v72, v73, v74, v75) = (v108, v113, v95, v107, v104, v105);
								continue 'l6;
							} else {
								(v78, v79) = (v107, v105);
								break 'b12;
							}
						} else {
							(v78, v79) = (v73, v75);
							break 'b12;
						}
					} else {
						(v78, v79) = (v73, v75);
						break 'b12;
					}
				}
				'b17: {
					v81 = cne_r(v78, splat(1u32 as u32));
					v82 = and_r(v58, v81);
					v83 = any(&v82);
					if v83 {
						sta_u32(a3, v82, a2);
						v117 = bsl_r(v82, splat(5u32 as u32), splat(v57 as u32));
						v118 = orr_r(v56, v82);
						(v121, v122) = (v118, v117);
						break 'b17;
					} else {
						(v121, v122) = (v56, splat(v57 as u32));
						break 'b17;
					}
				}
				v123 = bic_r(v58, v121);
				v124 = any(&v123);
				if v124 {
					'b22: {
						v126 = i77559b4695a47a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v123, a0, v79, 29u32);
						v128 = cne_r(v126, splat(4294967295u32 as u32));
						v129 = and_r(v123, v128);
						v130 = any(&v129);
						if v130 {
							sta_u32(a3, v129, v79);
							v134 = bsl_r(v129, splat(6u32 as u32), v122);
							v135 = orr_r(v121, v129);
							(v138, v139) = (v135, v134);
							break 'b22;
						} else {
							(v138, v139) = (v121, v122);
							break 'b22;
						}
					}
					v140 = bic_r(v123, v138);
					v141 = any(&v140);
					if v141 {
						'b27: {
							v143 = i77559b4695a47a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v140, a0, a2, 28u32);
							v145 = cne_r(v143, splat(4294967295u32 as u32));
							v146 = and_r(v140, v145);
							v147 = any(&v146);
							if v147 {
								sta_u32(a3, v146, a2);
								v151 = bsl_r(v146, splat(7u32 as u32), v139);
								v152 = orr_r(v138, v146);
								(v155, v156) = (v152, v151);
								break 'b27;
							} else {
								(v155, v156) = (v138, v139);
								break 'b27;
							}
						}
						v157 = bic_r(v140, v155);
						v158 = any(&v157);
						if v158 {
							v160 = fla((cx.fp as u64).wrapping_add(1792), 8);
							v161 = i2bd62979367c3f2d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v157, a0, v79, v160, a3);
							v163 = cne_r(v161, splat(4294967295u32 as u32));
							v164 = and_r(v157, v163);
							v165 = bsl_r(v164, v161, v156);
							v166 = orr_r(v155, v164);
							v167 = bic_r(v157, v166);
							v168 = any(&v167);
							if v168 {
								'b34: {
									v171 = add64(a0, splat64(168u64 as u64));
									v172 = lda_u64(v171, v167);
									v173 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v174 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
									i2feaca0c19069bd1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v167, a1, 0u32, v172, v173, v174, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v176 = i77559b4695a47a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v167, a0, v79, 30u32);
									v178 = cne_r(v176, splat(4294967295u32 as u32));
									v179 = and_r(v167, v178);
									v180 = any(&v179);
									if v180 {
										v183 = ia770b86727bf7bc8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v179, a0, a1, a2, splat((-1i64 as i32) as u32), v176, a3);
										v185 = cne_r(v183, splat(4294967295u32 as u32));
										v186 = and_r(v179, v185);
										v187 = bsl_r(v186, v183, v165);
										v188 = orr_r(v166, v186);
										(v191, v192) = (v188, v187);
										break 'b34;
									} else {
										(v191, v192) = (v166, v165);
										break 'b34;
									}
								}
								v193 = bic_r(v167, v191);
								v194 = any(&v193);
								if v194 {
									v196 = i77559b4695a47a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v193, a0, a2, 27u32);
									v198 = ceq_r(v196, splat(4294967295u32 as u32));
									v199 = and_r(v193, v198);
									v200 = bsl_r(v199, splat(4294967295u32 as u32), v192);
									v201 = orr_r(v191, v199);
									v202 = bic_r(v193, v201);
									v203 = any(&v202);
									if v203 {
										'b41: {
											v206 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v202, a0, v196);
											v209 = cne_r(and_r(v206, splat(65535u32 as u32)), splat(23u32 as u32));
											v210 = and_r(v202, v209);
											v211 = any(&v210);
											if v211 {
												sta_u32(a3, v210, v196);
												v215 = bsl_r(v210, splat(8u32 as u32), v200);
												v216 = orr_r(v201, v210);
												(v219, v220) = (v216, v215);
												break 'b41;
											} else {
												(v219, v220) = (v201, v200);
												break 'b41;
											}
										}
										v221 = bic_r(v202, v219);
										v222 = any(&v221);
										if v222 {
											v224 = lda_u64(v61, v221);
											v225 = lda_u64(v61, v221);
											v226 = i8d40a63cef348363(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v221, v224, v63, v225, v196);
											(v229, v230, v231, v232, v233, v234, v235, v236) = (v221, v226, v219, splat(v8 as u32), splat((0i64 as i32) as u32), v220, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v237 = any(&v229);
													if v237 {
														v245 = cne_r(v230, splat(4294967295u32 as u32));
														v246 = and_r(v229, v245);
														v247 = any(&v246);
														if v247 {
															'b54: {
																v250 = iaac7dd73f2b3798d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v246, a0, v230);
																v252 = ceq_r(v250, R([vdupq_n_u32(0); 1]));
																v253 = and_r(v246, v252);
																v254 = bic_r(v246, v253);
																v255 = bic_r(v254, v231);
																v256 = any(&v255);
																if v256 {
																	'b55: {
																		v259 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v255, a0, v230);
																		v261 = bsl_r(v255, and_r(v259, splat(65535u32 as u32)), v232);
																		v263 = ceq_r(v261, splat(25u32 as u32));
																		v264 = and_r(v255, v263);
																		v265 = bic_r(v255, v263);
																		v266 = any(&v264);
																		if v266 {
																			v279 = lda_u64(add64(a0, splat64(176u64 as u64)), v264);
																			v280 = ie7fd357a59cc4906(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v264, a0, a1, a2, v233, v279, v230, a3);
																			v282 = cne_r(v280, splat(4294967295u32 as u32));
																			v283 = and_r(v264, v282);
																			v284 = bsl_r(v283, v280, v234);
																			v285 = orr_r(v231, v283);
																			(v288, v289) = (v284, v285);
																			break 'b55;
																		} else {
																			(v288, v289) = (v234, v231);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v290 = any(&v265);
																		if v290 {
																			'b65: {
																				v293 = ceq_r(v261, splat(26u32 as u32));
																				v294 = and_r(v265, v293);
																				v295 = bic_r(v265, v293);
																				v296 = any(&v294);
																				if v296 {
																					'b66: {
																						v308 = i77559b4695a47a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v294, a0, v230, 33u32);
																						v310 = ceq_r(v308, splat(4294967295u32 as u32));
																						v311 = and_r(v294, v310);
																						v312 = any(&v311);
																						if v312 {
																							sta_u32(a3, v311, v230);
																							v321 = bsl_r(v311, splat(9u32 as u32), v288);
																							v322 = orr_r(v289, v311);
																							(v325, v326) = (v322, v321);
																							break 'b66;
																						} else {
																							(v325, v326) = (v289, v288);
																							break 'b66;
																						}
																					}
																					v327 = bic_r(v294, v253);
																					v328 = bic_r(v327, v325);
																					v329 = any(&v328);
																					if v329 {
																						'b78: {
																							v331 = i3d344a122c21cdc0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v328, a0, v308);
																							v333 = bsl_r(v328, and_r(v331, splat(65535u32 as u32)), v235);
																							v335 = cne_r(v333, splat(25u32 as u32));
																							v336 = and_r(v328, v335);
																							v337 = any(&v336);
																							if v337 {
																								sta_u32(a3, v336, v308);
																								v341 = bsl_r(v336, splat(10u32 as u32), v326);
																								v342 = orr_r(v325, v336);
																								(v345, v346) = (v342, v341);
																								break 'b78;
																							} else {
																								(v345, v346) = (v325, v326);
																								break 'b78;
																							}
																						}
																						v347 = bic_r(v328, v253);
																						v348 = bic_r(v347, v345);
																						v349 = any(&v348);
																						if v349 {
																							v352 = lda_u64(add64(a0, splat64(184u64 as u64)), v348);
																							v353 = ie7fd357a59cc4906(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v348, a0, a1, a2, v233, v352, v308, a3);
																							v355 = cne_r(v353, splat(4294967295u32 as u32));
																							v356 = and_r(v348, v355);
																							v357 = bsl_r(v356, v353, v346);
																							v358 = orr_r(v345, v356);
																							(v315, v316, v317) = (v357, v358, v333);
																							break 'b65;
																						} else {
																							(v315, v316, v317) = (v346, v345, v333);
																							break 'b65;
																						}
																					} else {
																						(v315, v316, v317) = (v326, v325, v235);
																						break 'b65;
																					}
																				} else {
																					(v315, v316, v317) = (v288, v289, v235);
																					break 'b65;
																				}
																			}
																			v318 = any(&v295);
																			if v318 {
																				'b77: {
																					v362 = ceq_r(v261, splat(27u32 as u32));
																					v363 = and_r(v295, v362);
																					v364 = bic_r(v295, v362);
																					v365 = any(&v363);
																					if v365 {
																						'b79: {
																							v368 = i77559b4695a47a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v363, a0, v230, 35u32);
																							v370 = ceq_r(v368, splat(4294967295u32 as u32));
																							v371 = and_r(v363, v370);
																							v372 = any(&v371);
																							if v372 {
																								sta_u32(a3, v371, v230);
																								v381 = bsl_r(v371, splat(11u32 as u32), v315);
																								v382 = orr_r(v316, v371);
																								(v385, v386) = (v382, v381);
																								break 'b79;
																							} else {
																								(v385, v386) = (v316, v315);
																								break 'b79;
																							}
																						}
																						v387 = bic_r(v363, v253);
																						v388 = bic_r(v387, v385);
																						v389 = any(&v388);
																						if v389 {
																							v391 = lda_u64(v171, v388);
																							v392 = sx64(v233);
																							v393 = ((-1i64 as i32) as i64);
																							v395 = lda_u64(add64(a0, splat64(192u64 as u64)), v388);
																							v396 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v388, a0, v368);
																							i2feaca0c19069bd1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v388, a1, 1u32, v391, v173, v392, v393, v395, v396);
																							(v400, v401, v402, v403, v404) = (v388, splat(0u32 as u32), v236, v386, v385);
																							'l86: loop {
																								v405 = any(&v400);
																								if v405 {
																									v408 = clt_r(v401, splat(2u32 as u32));
																									v409 = and_r(v400, v408);
																									v410 = any(&v409);
																									if v410 {
																										'b93: {
																											v414 = ceq_r(v401, splat(0u32 as u32));
																											v415 = and_r(v409, v414);
																											v416 = bic_r(v409, v414);
																											v418 = bsl_r(v416, splat(36u32 as u32), bsl_r(v415, splat(34u32 as u32), v402));
																											v419 = (words1(v418)[first(&v409) & 15] as u32);
																											v420 = i77559b4695a47a15(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v409, a0, v230, v419);
																											v422 = ceq_r(v420, splat(4294967295u32 as u32));
																											v423 = and_r(v409, v422);
																											v424 = any(&v423);
																											if v424 {
																												sta_u32(a3, v423, v230);
																												v428 = bsl_r(v423, splat(12u32 as u32), v403);
																												v429 = orr_r(v404, v423);
																												(v432, v433) = (v429, v428);
																												break 'b93;
																											} else {
																												(v432, v433) = (v404, v403);
																												break 'b93;
																											}
																										}
																										'b96: {
																											v434 = bic_r(v409, v432);
																											v435 = any(&v434);
																											if v435 {
																												v437 = lda_u64(v171, v434);
																												v438 = cat_w(v401, R([vdupq_n_u32(0); 1]));
																												i2feaca0c19069bd1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v434, a1, 2u32, v437, v173, v392, v393, v438, cat_w(v420, R([vdupq_n_u32(0); 1])));
																												v441 = i61537477d03f429b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v434, a0, a1, v420, a3);
																												v443 = cne_r(v441, splat(4294967295u32 as u32));
																												v444 = and_r(v434, v443);
																												v445 = bsl_r(v444, v441, v433);
																												v446 = orr_r(v432, v444);
																												(v449, v450) = (v446, v445);
																												break 'b96;
																											} else {
																												(v449, v450) = (v432, v433);
																												break 'b96;
																											}
																										}
																										v451 = bic_r(v409, v449);
																										v452 = any(&v451);
																										if v452 {
																											v455 = bsl_r(v451, add_r(v401, splat(1u32 as u32)), v401);
																											(v400, v401, v402, v403, v404) = (v451, v455, v418, v450, v449);
																											continue 'l86;
																										} else {
																											(v375, v376, v377) = (v450, v449, v418);
																											break 'b77;
																										}
																									} else {
																										(v375, v376, v377) = (v403, v404, v402);
																										break 'b77;
																									}
																								} else {
																									(v375, v376, v377) = (v403, v404, v402);
																									break 'b77;
																								}
																							}
																						} else {
																							(v375, v376, v377) = (v386, v385, v236);
																							break 'b77;
																						}
																					} else {
																						(v375, v376, v377) = (v315, v316, v236);
																						break 'b77;
																					}
																				}
																				v378 = any(&v364);
																				if v378 {
																					sta_u32(a3, v364, v230);
																					v459 = bsl_r(v364, splat(13u32 as u32), v375);
																					v460 = orr_r(v376, v364);
																					(v299, v300, v301, v302) = (v460, v459, v317, v377);
																					break 'b62;
																				} else {
																					(v299, v300, v301, v302) = (v376, v375, v317, v377);
																					break 'b62;
																				}
																			} else {
																				(v299, v300, v301, v302) = (v316, v315, v317, v236);
																				break 'b62;
																			}
																		} else {
																			(v299, v300, v301, v302) = (v289, v288, v235, v236);
																			break 'b62;
																		}
																	}
																	v303 = bic_r(v255, v253);
																	v304 = bic_r(v303, v299);
																	v306 = bsl_r(v304, add_r(v233, splat((1i64 as i32) as u32)), v233);
																	(v269, v270, v271, v272, v273, v274) = (v299, v261, v306, v300, v301, v302);
																	break 'b54;
																} else {
																	(v269, v270, v271, v272, v273, v274) = (v231, v232, v233, v234, v235, v236);
																	break 'b54;
																}
															}
															v275 = bic_r(v246, v269);
															v276 = any(&v275);
															if v276 {
																v463 = ifdde37bc85738160(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v275, a0, v196, v230);
																v464 = bsl_r(v275, v463, v230);
																(v229, v230, v231, v232, v233, v234, v235, v236) = (v275, v464, v269, v270, v271, v272, v273, v274);
																continue 'l44;
															} else {
																(v239, v240) = (v269, v272);
																break 'b49;
															}
														} else {
															(v239, v240) = (v231, v234);
															break 'b49;
														}
													} else {
														(v239, v240) = (v231, v234);
														break 'b49;
													}
												}
												v241 = bic_r(v221, v239);
												v242 = bsl_r(v241, splat(4294967295u32 as u32), v240);
												v68 = v242;
												break 'b7;
											}
										} else {
											v68 = v220;
											break 'b7;
										}
									} else {
										v68 = v200;
										break 'b7;
									}
								} else {
									v68 = v192;
									break 'b7;
								}
							} else {
								v68 = v165;
								break 'b7;
							}
						} else {
							v68 = v156;
							break 'b7;
						}
					} else {
						v68 = v139;
						break 'b7;
					}
				} else {
					v68 = v122;
					break 'b7;
				}
			}
		} else {
			v68 = splat(v57 as u32);
			break 'b7;
		}
	}
	return v68;
}

/// `wave_retract_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ee1d370054953e(cx: Cx) {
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
	i676422204fcf93ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7fb8f96af5ebd32(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

