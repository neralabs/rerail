//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6639d595628d838(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20) = (v1, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				v21 = any(&v18);
				if v21 {
					v24 = lda_u32(add64(a0, splat64(24u64 as u64)), v18);
					v26 = clt_r(v19, v24);
					v27 = and_r(v18, v26);
					v28 = any(&v27);
					if v28 {
						v35 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v19, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v27);
						v37 = ceq_r(v35, splat(16u32 as u32));
						v38 = bic_r(v27, v37);
						v41 = bsl_r(v27, add_r(v20, bsl_r(v38, splat(0u32 as u32), splat(1u32 as u32))), v20);
						if v28 {
							v45 = bsl_r(v27, add_r(v19, splat(1u32 as u32)), v19);
							(v18, v19, v20) = (v27, v45, v41);
							continue 'l3;
						} else {
							v16 = v41;
							break 'b4;
						}
					} else {
						v16 = v20;
						break 'b4;
					}
				} else {
					v16 = v20;
					break 'b4;
				}
			}
		} else {
			v14 = i7c85f44953c445eb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v16 = splat(v14 as u32);
			break 'b4;
		}
	}
	return v16;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6690c83fb5c0cc6(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia677884e07f88be6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a1)[first(&v2)] as u64);
	v24 = eq64(a1, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = lda_u64(a1, v2);
			v31 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
			v32 = mul_r(splat(4u32 as u32), a2);
			v36 = lda_u32(add64(v29, cat_w(add_r(v31, v32), R([vdupq_n_u32(0); 1]))), v2);
			v38 = lda_u32(add64(a0, splat64(208u64 as u64)), v2);
			v39 = (words1(v38)[first(&v2)] as u32);
			v40 = i44cd1cf4638c60b7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v39, v36);
			v41 = lda_u64(a1, v2);
			v43 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
			v47 = lda_u32(add64(v41, cat_w(add_r(v43, v32), R([vdupq_n_u32(0); 1]))), v2);
			v48 = cne_r(v47, splat(1u32 as u32));
			v51 = and_r(v48, ceq_r(v40, splat(4294967295u32 as u32)));
			v52 = and_r(v2, v51);
			v53 = any(&v52);
			if v53 {
				v57 = lda_u64(a1, v52);
				{ let a = l64(add64(v57, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v52); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			v62 = ceq_r(v48, R([vdupq_n_u32(0); 1]));
			v65 = and_r(v62, cne_r(v40, splat(4294967295u32 as u32)));
			v66 = and_r(v2, v65);
			v67 = any(&v66);
			if v67 {
				v69 = lda_u64(a1, v66);
				{ let a = l64(add64(v69, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v74 = v62;
			v75 = and_r(v2, v74);
			v77 = lda_u64(add64(a0, splat64(176u64 as u64)), v75);
			v79 = and_r(v62, ne64(v77, splat64(0u64 as u64)));
			v80 = v79;
			v81 = and_r(v2, v80);
			v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v81);
			v85 = lda_u32(add64(v83, splat64(8u64 as u64)), v81);
			v87 = and_r(v79, cne_r(v85, splat(0u32 as u32)));
			v88 = v87;
			v89 = and_r(v2, v88);
			v90 = any(&v89);
			if v90 {
				v92 = id6a02d9d4e07add7(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a0, a1, a2);
				v94 = bsl_r(v89, ceq_r(v92, R([vdupq_n_u32(0); 1])), v87);
				v97 = v94;
				break 'b11;
			} else {
				v97 = v87;
				break 'b11;
			}
		}
		'b14: {
			v98 = v97;
			v99 = and_r(v2, v98);
			v100 = any(&v99);
			if v100 {
				v102 = lda_u64(a1, v99);
				{ let a = l64(add64(v102, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v99); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v107 = lda_u64(a1, v2);
		v109 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
		v112 = add64(v107, cat_w(add_r(v109, v32), R([vdupq_n_u32(0); 1])));
		v113 = v48;
		v114 = bic_r(v2, v113);
		sta_u32(v112, v2, bsl_r(v114, splat(4294967295u32 as u32), v40));
		return ;
	} else {
		iaa8c8f632401fc9a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, a2);
		return ;
	}
}

/// `sha_block`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia67f3f07c35f28d2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v11: R<1>;
	let mut v89: u32;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u64;
	let mut v160: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: u64;
	let mut v210: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: u64;
	let mut v220: u64;
	let mut v222: u64;
	let mut v224: u64;
	let mut v226: u64;
	let mut v228: u64;
	let mut v230: u64;
	let mut v232: u64;
	let mut v234: u64;
	let mut v236: u64;
	let mut v238: u64;
	let mut v240: u64;
	let mut v242: u64;
	let mut v244: u64;
	let mut v249: u32;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v262: u32;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v265: u32;
	let mut v268: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v290: R<2>;
	let mut v292: u64;
	let mut v298: u32;
	let mut v306: u32;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v322: u32;
	let mut v325: u64;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v338: R<1>;
	let mut v341: u64;
	let mut v342: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v356: u64;
	let mut v357: R<2>;
	let mut v360: u64;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: u64;
	let mut v368: R<1>;
	let mut v390: u32;
	let mut v373: R<2>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v384: R<1>;
	let mut v385: R<2>;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v388: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v425: u64;
	let mut v427: u32;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v477: u32;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	v11 = k;
	v89 = 0u32;
	v106 = (l64(a0)[first(&v11)] as u64);
	v108 = eq64(a0, splat64(v106 as u64));
	v109 = bic_r(v11, v108);
	v110 = (l64(a1)[first(&v11)] as u64);
	v112 = eq64(a1, splat64(v110 as u64));
	v113 = bic_r(v11, v112);
	v114 = orr_r(v109, v113);
	v115 = any(&v114);
	if v115 {
		v117 = (cx.fp as u64 + 1280);
		core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 256);
		(((v117 as u64)) as *mut u32).write_unaligned(1116352408u32);
		v120 = (cx.fp as u64 + 1284);
		(((v120 as u64)) as *mut u32).write_unaligned(1899447441u32);
		v122 = (cx.fp as u64 + 1288);
		(((v122 as u64)) as *mut u32).write_unaligned(3049323471u32);
		v124 = (cx.fp as u64 + 1292);
		(((v124 as u64)) as *mut u32).write_unaligned(3921009573u32);
		v126 = (cx.fp as u64 + 1296);
		(((v126 as u64)) as *mut u32).write_unaligned(961987163u32);
		v128 = (cx.fp as u64 + 1300);
		(((v128 as u64)) as *mut u32).write_unaligned(1508970993u32);
		v130 = (cx.fp as u64 + 1304);
		(((v130 as u64)) as *mut u32).write_unaligned(2453635748u32);
		v132 = (cx.fp as u64 + 1308);
		(((v132 as u64)) as *mut u32).write_unaligned(2870763221u32);
		v134 = (cx.fp as u64 + 1312);
		(((v134 as u64)) as *mut u32).write_unaligned(3624381080u32);
		v136 = (cx.fp as u64 + 1316);
		(((v136 as u64)) as *mut u32).write_unaligned(310598401u32);
		v138 = (cx.fp as u64 + 1320);
		(((v138 as u64)) as *mut u32).write_unaligned(607225278u32);
		v140 = (cx.fp as u64 + 1324);
		(((v140 as u64)) as *mut u32).write_unaligned(1426881987u32);
		v142 = (cx.fp as u64 + 1328);
		(((v142 as u64)) as *mut u32).write_unaligned(1925078388u32);
		v144 = (cx.fp as u64 + 1332);
		(((v144 as u64)) as *mut u32).write_unaligned(2162078206u32);
		v146 = (cx.fp as u64 + 1336);
		(((v146 as u64)) as *mut u32).write_unaligned(2614888103u32);
		v148 = (cx.fp as u64 + 1340);
		(((v148 as u64)) as *mut u32).write_unaligned(3248222580u32);
		v150 = (cx.fp as u64 + 1344);
		(((v150 as u64)) as *mut u32).write_unaligned(3835390401u32);
		v152 = (cx.fp as u64 + 1348);
		(((v152 as u64)) as *mut u32).write_unaligned(4022224774u32);
		v154 = (cx.fp as u64 + 1352);
		(((v154 as u64)) as *mut u32).write_unaligned(264347078u32);
		v156 = (cx.fp as u64 + 1356);
		(((v156 as u64)) as *mut u32).write_unaligned(604807628u32);
		v158 = (cx.fp as u64 + 1360);
		(((v158 as u64)) as *mut u32).write_unaligned(770255983u32);
		v160 = (cx.fp as u64 + 1364);
		(((v160 as u64)) as *mut u32).write_unaligned(1249150122u32);
		v162 = (cx.fp as u64 + 1368);
		(((v162 as u64)) as *mut u32).write_unaligned(1555081692u32);
		v164 = (cx.fp as u64 + 1372);
		(((v164 as u64)) as *mut u32).write_unaligned(1996064986u32);
		v166 = (cx.fp as u64 + 1376);
		(((v166 as u64)) as *mut u32).write_unaligned(2554220882u32);
		v168 = (cx.fp as u64 + 1380);
		(((v168 as u64)) as *mut u32).write_unaligned(2821834349u32);
		v170 = (cx.fp as u64 + 1384);
		(((v170 as u64)) as *mut u32).write_unaligned(2952996808u32);
		v172 = (cx.fp as u64 + 1388);
		(((v172 as u64)) as *mut u32).write_unaligned(3210313671u32);
		v174 = (cx.fp as u64 + 1392);
		(((v174 as u64)) as *mut u32).write_unaligned(3336571891u32);
		v176 = (cx.fp as u64 + 1396);
		(((v176 as u64)) as *mut u32).write_unaligned(3584528711u32);
		v178 = (cx.fp as u64 + 1400);
		(((v178 as u64)) as *mut u32).write_unaligned(113926993u32);
		v180 = (cx.fp as u64 + 1404);
		(((v180 as u64)) as *mut u32).write_unaligned(338241895u32);
		v182 = (cx.fp as u64 + 1408);
		(((v182 as u64)) as *mut u32).write_unaligned(666307205u32);
		v184 = (cx.fp as u64 + 1412);
		(((v184 as u64)) as *mut u32).write_unaligned(773529912u32);
		v186 = (cx.fp as u64 + 1416);
		(((v186 as u64)) as *mut u32).write_unaligned(1294757372u32);
		v188 = (cx.fp as u64 + 1420);
		(((v188 as u64)) as *mut u32).write_unaligned(1396182291u32);
		v190 = (cx.fp as u64 + 1424);
		(((v190 as u64)) as *mut u32).write_unaligned(1695183700u32);
		v192 = (cx.fp as u64 + 1428);
		(((v192 as u64)) as *mut u32).write_unaligned(1986661051u32);
		v194 = (cx.fp as u64 + 1432);
		(((v194 as u64)) as *mut u32).write_unaligned(2177026350u32);
		v196 = (cx.fp as u64 + 1436);
		(((v196 as u64)) as *mut u32).write_unaligned(2456956037u32);
		v198 = (cx.fp as u64 + 1440);
		(((v198 as u64)) as *mut u32).write_unaligned(2730485921u32);
		v200 = (cx.fp as u64 + 1444);
		(((v200 as u64)) as *mut u32).write_unaligned(2820302411u32);
		v202 = (cx.fp as u64 + 1448);
		(((v202 as u64)) as *mut u32).write_unaligned(3259730800u32);
		v204 = (cx.fp as u64 + 1452);
		(((v204 as u64)) as *mut u32).write_unaligned(3345764771u32);
		v206 = (cx.fp as u64 + 1456);
		(((v206 as u64)) as *mut u32).write_unaligned(3516065817u32);
		v208 = (cx.fp as u64 + 1460);
		(((v208 as u64)) as *mut u32).write_unaligned(3600352804u32);
		v210 = (cx.fp as u64 + 1464);
		(((v210 as u64)) as *mut u32).write_unaligned(4094571909u32);
		v212 = (cx.fp as u64 + 1468);
		(((v212 as u64)) as *mut u32).write_unaligned(275423344u32);
		v214 = (cx.fp as u64 + 1472);
		(((v214 as u64)) as *mut u32).write_unaligned(430227734u32);
		v216 = (cx.fp as u64 + 1476);
		(((v216 as u64)) as *mut u32).write_unaligned(506948616u32);
		v218 = (cx.fp as u64 + 1480);
		(((v218 as u64)) as *mut u32).write_unaligned(659060556u32);
		v220 = (cx.fp as u64 + 1484);
		(((v220 as u64)) as *mut u32).write_unaligned(883997877u32);
		v222 = (cx.fp as u64 + 1488);
		(((v222 as u64)) as *mut u32).write_unaligned(958139571u32);
		v224 = (cx.fp as u64 + 1492);
		(((v224 as u64)) as *mut u32).write_unaligned(1322822218u32);
		v226 = (cx.fp as u64 + 1496);
		(((v226 as u64)) as *mut u32).write_unaligned(1537002063u32);
		v228 = (cx.fp as u64 + 1500);
		(((v228 as u64)) as *mut u32).write_unaligned(1747873779u32);
		v230 = (cx.fp as u64 + 1504);
		(((v230 as u64)) as *mut u32).write_unaligned(1955562222u32);
		v232 = (cx.fp as u64 + 1508);
		(((v232 as u64)) as *mut u32).write_unaligned(2024104815u32);
		v234 = (cx.fp as u64 + 1512);
		(((v234 as u64)) as *mut u32).write_unaligned(2227730452u32);
		v236 = (cx.fp as u64 + 1516);
		(((v236 as u64)) as *mut u32).write_unaligned(2361852424u32);
		v238 = (cx.fp as u64 + 1520);
		(((v238 as u64)) as *mut u32).write_unaligned(2428436474u32);
		v240 = (cx.fp as u64 + 1524);
		(((v240 as u64)) as *mut u32).write_unaligned(2756734187u32);
		v242 = (cx.fp as u64 + 1528);
		(((v242 as u64)) as *mut u32).write_unaligned(3204031479u32);
		v244 = (cx.fp as u64 + 1532);
		(((v244 as u64)) as *mut u32).write_unaligned(3329325298u32);
		(v249, v250) = (0u32, splat(v89 as u32));
		'l3: loop {
			'b7: {
				v251 = any(&v11);
				if v251 {
					(v262, v263, v264) = (0u32, v250, splat(0u32 as u32));
					'l6: loop {
						v265 = 64u32.wrapping_mul(a4);
						v268 = v265.wrapping_add(4u32.wrapping_mul(v249)).wrapping_add(v262);
						v270 = clt_r(splat(v268 as u32), a3);
						v271 = and_r(v11, v270);
						v272 = bic_r(v11, v270);
						v276 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v268 as u32)), R([vdupq_n_u32(0); 1]))), v271);
						v278 = bsl_r(v271, v276, v263);
						v280 = ceq_r(splat(v268 as u32), a3);
						v281 = and_r(v272, v280);
						v282 = bic_r(v272, v280);
						v284 = bsl_r(v282, splat(0u32 as u32), bsl_r(v281, splat(128u32 as u32), v278));
						v286 = orr_r(R(core::array::from_fn(|r| vshlq_u32(v264.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))), v284);
						if v251 {
							v298 = v262.wrapping_add(1u32);
							if v251 {
								if ((v298 < 4u32)) {
									(v262, v263, v264) = (v298, v284, v286);
									continue 'l6;
								} else {
									(v288, v289) = (v286, v284);
									break 'b7;
								}
							} else {
								(v288, v289) = (v286, v284);
								break 'b7;
							}
						} else {
							(v288, v289) = (v286, v284);
							break 'b7;
						}
					}
				} else {
					(v288, v289) = (splat(0u32 as u32), v250);
					break 'b7;
				}
			}
			'b16: {
				v290 = fla(cx.fp as u64 + 9472, 256);
				v292 = ((v249 as u64)).wrapping_mul(4u64);
				{ let i = words1(iota(0)); stj_u32(v11, v288, |j| (((cx.fp as u64 + 9472).wrapping_add((v292 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
				if v251 {
					v306 = v249.wrapping_add(1u32);
					if v251 {
						if ((v306 < 16u32)) {
							(v249, v250) = (v306, v289);
							continue 'l3;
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
			'b23: {
				v255 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				v258 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v255);
				v259 = and_r(v11, v258);
				v260 = any(&v259);
				if v260 {
					v314 = fla(cx.fp as u64 + 9528, 256);
					{ let i = words1(iota(0)); stj_u32(v259, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9528)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v317 = fla(cx.fp as u64 + 9532, 256);
					{ let i = words1(iota(0)); stj_u32(v259, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 9532)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v322 = 16u32;
					break 'b23;
				} else {
					v322 = 16u32;
					break 'b23;
				}
			}
			'l23: loop {
				'b28: {
					v325 = ((v322.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
					v326 = add64(v290, splat64(v325 as u64));
					v327 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v328 = R(core::array::from_fn(|r| vshlq_u32(v327.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
					v330 = orr_r(v328, R(core::array::from_fn(|r| vshlq_u32(v327.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))))));
					v331 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v332 = R(core::array::from_fn(|r| vshlq_u32(v331.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32)))));
					v335 = eor_r(v330, orr_r(v332, R(core::array::from_fn(|r| vshlq_u32(v331.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32)))))));
					v336 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v325 as u64))) as *const u8, iota(0), 256);
					v338 = eor_r(v335, R(core::array::from_fn(|r| vshlq_u32(v336.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))));
					v341 = ((v322.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
					v342 = add64(v290, splat64(v341 as u64));
					v343 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v344 = R(core::array::from_fn(|r| vshlq_u32(v343.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
					v346 = orr_r(v344, R(core::array::from_fn(|r| vshlq_u32(v343.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))))));
					v347 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v348 = R(core::array::from_fn(|r| vshlq_u32(v347.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32)))));
					v351 = eor_r(v346, orr_r(v348, R(core::array::from_fn(|r| vshlq_u32(v347.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32)))))));
					v352 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v341 as u64))) as *const u8, iota(0), 256);
					v354 = eor_r(v351, R(core::array::from_fn(|r| vshlq_u32(v352.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
					v356 = ((v322 as u64)).wrapping_mul(4u64);
					v357 = add64(v290, splat64(v356 as u64));
					v360 = ((v322.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
					v362 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v360 as u64))) as *const u8, iota(0), 256);
					v363 = add_r(v362, v338);
					v366 = ((v322.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
					v368 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v366 as u64))) as *const u8, iota(0), 256);
					{ let i = words1(iota(0)); stj_u32(v11, add_r(add_r(v363, v368), v354), |j| (((cx.fp as u64 + 9472).wrapping_add((v356 as u64))).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					if v251 {
						v390 = v322.wrapping_add(1u32);
						if v251 {
							if ((v390 < 64u32)) {
								v322 = v390;
								continue 'l23;
							} else {
								break 'b28;
							}
						} else {
							break 'b28;
						}
					} else {
						break 'b28;
					}
				}
				v373 = add64(a0, splat64(0u64 as u64));
				v374 = lda_u32(v373, v11);
				v375 = add64(a0, splat64(4u64 as u64));
				v376 = lda_u32(v375, v11);
				v377 = add64(a0, splat64(8u64 as u64));
				v378 = lda_u32(v377, v11);
				v379 = add64(a0, splat64(12u64 as u64));
				v380 = lda_u32(v379, v11);
				v381 = add64(a0, splat64(16u64 as u64));
				v382 = lda_u32(v381, v11);
				v383 = add64(a0, splat64(20u64 as u64));
				v384 = lda_u32(v383, v11);
				v385 = add64(a0, splat64(24u64 as u64));
				v386 = lda_u32(v385, v11);
				v387 = add64(a0, splat64(28u64 as u64));
				v388 = lda_u32(v387, v11);
				(v398, v399, v400, v401, v402, v403, v404, v405, v406) = (v382, v384, v386, v388, 0u32, v374, v376, v378, v380);
				'l31: loop {
					'b36: {
						v407 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32)))));
						v409 = orr_r(v407, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))))));
						v410 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32)))));
						v413 = eor_r(v409, orr_r(v410, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32)))))));
						v414 = R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32)))));
						v417 = eor_r(v413, orr_r(v414, R(core::array::from_fn(|r| vshlq_u32(v398.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32)))))));
						v418 = and_r(v398, v399);
						v421 = eor_r(v418, and_r(mvn_r(v398), v400));
						v423 = add_r(add_r(v401, v417), v421);
						v425 = ((v402 as u64)).wrapping_mul(4u64);
						v427 = (((v117.wrapping_add(v425) as u64)) as *const u32).read_unaligned();
						v428 = add_r(v423, splat(v427 as u32));
						v430 = ld_u32(((cx.fp as u64 + 9472).wrapping_add((v425 as u64))) as *const u8, iota(0), 256);
						v431 = add_r(v428, v430);
						v432 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32)))));
						v434 = orr_r(v432, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))))));
						v435 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32)))));
						v438 = eor_r(v434, orr_r(v435, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32)))))));
						v439 = R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32)))));
						v442 = eor_r(v438, orr_r(v439, R(core::array::from_fn(|r| vshlq_u32(v403.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32)))))));
						v443 = and_r(v403, v404);
						v445 = eor_r(v443, and_r(v403, v405));
						v447 = eor_r(v445, and_r(v404, v405));
						v448 = add_r(v406, v431);
						v450 = add_r(add_r(v431, v442), v447);
						if v251 {
							v477 = v402.wrapping_add(1u32);
							if v251 {
								if ((v477 < 64u32)) {
									(v398, v399, v400, v401, v402, v403, v404, v405, v406) = (v448, v398, v399, v400, v477, v450, v403, v404, v405);
									continue 'l31;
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
					v452 = lda_u32(v373, v11);
					sta_u32(v373, v11, add_r(v452, v450));
					v455 = lda_u32(v375, v11);
					sta_u32(v375, v11, add_r(v455, v403));
					v458 = lda_u32(v377, v11);
					sta_u32(v377, v11, add_r(v458, v404));
					v461 = lda_u32(v379, v11);
					sta_u32(v379, v11, add_r(v461, v405));
					v464 = lda_u32(v381, v11);
					sta_u32(v381, v11, add_r(v464, v448));
					v467 = lda_u32(v383, v11);
					sta_u32(v383, v11, add_r(v467, v398));
					v470 = lda_u32(v385, v11);
					sta_u32(v385, v11, add_r(v470, v399));
					v473 = lda_u32(v387, v11);
					sta_u32(v387, v11, add_r(v473, v400));
					return ;
				}
			}
		}
	} else {
		if02683675423ebca(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v106, v110, a2, a3, a4);
		return ;
	}
}

/// `sk_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7004ae6102d7643(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v48: R<1>;
	let mut v49: i64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v74: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: u64;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v222: R<1>;
	let mut v127: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v128: u64;
	let mut v145: bool;
	let mut v135: u32;
	let mut v147: R<2>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: u64;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v219: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v190: R<1>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, a1);
		v37 = v35;
		v39 = lo::<1, 2>(shr64(v37, (56u64 as u32) % 64));
		v41 = orr_r(shl64(v37, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v43, v44, v45) = (v9, v41, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v46 = any(&v43);
				if v46 {
					v61 = eq64(and_r(v44, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v62 = and_r(v43, v61);
					v63 = any(&v62);
					if v63 {
						v67 = bsl_w(v62, shl64(v44, (1u64 as u32) % 64), v44);
						v69 = bsl_r(v62, add_r(v45, splat(1u32 as u32)), v45);
						(v43, v44, v45) = (v62, v67, v69);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v48 = add_r(v45, splat(1u32 as u32));
			v49 = (v30 as i64);
			ife6c623e706fd671(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v35, v49.wrapping_neg());
			v52 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v52.wrapping_sub(v30));
			v55 = a0.wrapping_add(8u64);
			v56 = (((v55 as u64)) as *const u64).read_unaligned();
			if ((v56 == 2u64)) {
				i71b53ae5793a6ca2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v30);
				return ;
			} else {
				v74 = (((v55 as u64)) as *const u64).read_unaligned();
				if ((v74 == 1u64)) {
					ibe5ead1ef1e16d5a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v30);
					return ;
				} else {
					v79 = (((v55 as u64)) as *const u64).read_unaligned();
					if ((v79 == 0u64)) {
						v82 = i59a75c11e16afe4a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v49);
						v84 = ne64(v82, splat64((0i64 as i64) as u64));
						v85 = and_r(v9, v84);
						v86 = bic_r(v9, v85);
						v87 = any(&v86);
						if v87 {
							'b25: {
								if v87 {
									v127 = 0u32;
									'l24: loop {
										v128 = a0.wrapping_add(80u64);
										(((v128.wrapping_add(((v127 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v87 {
											v135 = v127.wrapping_add(1u32);
											if v87 {
												if ((v135 < 256u32)) {
													v127 = v135;
													continue 'l24;
												} else {
													(v143, v144) = (v86, splat(0u32 as u32));
													break 'b25;
												}
											} else {
												(v143, v144) = (v86, splat(0u32 as u32));
												break 'b25;
											}
										} else {
											(v143, v144) = (v86, splat(0u32 as u32));
											break 'b25;
										}
									}
								} else {
									(v143, v144) = (v86, splat(0u32 as u32));
									break 'b25;
								}
							}
							'l25: loop {
								v145 = any(&v143);
								if v145 {
									v147 = cat_w(v144, R([vdupq_n_u32(0); 1]));
									v149 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v151 = lt64(v147, splat64(v149 as u64));
									v152 = and_r(v143, v151);
									v153 = any(&v152);
									if v153 {
										'b39: {
											v156 = a0.wrapping_add(1360u64);
											v159 = add64(splat64(v156 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
											v161 = ld_u64((0u64.wrapping_add((v156 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v152, v144), 16);
											v163 = ge64s(splat64((0i64 as i64) as u64), v161);
											v164 = and_r(v152, v163);
											v165 = bic_r(v152, v164);
											v166 = bic_r(v165, v85);
											v167 = any(&v166);
											if v167 {
												v171 = ld_u64((0u64.wrapping_add((v156 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v166, v144), 16);
												v173 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v166, 0u64, 0u32, v171);
												v175 = v173;
												v177 = lo::<1, 2>(shr64(v175, (56u64 as u32) % 64));
												v179 = orr_r(shl64(v175, (8u64 as u32) % 64), splat64(128u64 as u64));
												(v185, v186, v187) = (v166, v179, splat(0u32 as u32));
												'l38: loop {
													'b46: {
														v188 = any(&v185);
														if v188 {
															v203 = eq64(and_r(v186, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
															v204 = and_r(v185, v203);
															v205 = any(&v204);
															if v205 {
																v209 = bsl_w(v204, shl64(v186, (1u64 as u32) % 64), v186);
																v211 = bsl_r(v204, add_r(v187, splat(1u32 as u32)), v187);
																(v185, v186, v187) = (v204, v209, v211);
																continue 'l38;
															} else {
																break 'b46;
															}
														} else {
															break 'b46;
														}
													}
													v190 = add_r(v187, splat(1u32 as u32));
													v191 = a0.wrapping_add(80u64);
													v193 = add64(splat64(v191 as u64), cat_w(v177, R([vdupq_n_u32(0); 1])));
													v194 = ld_u8((0u64.wrapping_add((v191 as u64))) as *const u8, ix_on(v166, v177), 1);
													v197 = cgt_r(v190, v194);
													v198 = and_r(v166, v197);
													v199 = any(&v198);
													if v199 {
														{ let i = words1(v177); stj_u8(v198, and_r(v190, splat(0xff)), |j| ((0u64.wrapping_add((v191 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b39;
													} else {
														break 'b39;
													}
												}
											} else {
												break 'b39;
											}
										}
										v182 = bic_r(v152, v85);
										v183 = any(&v182);
										if v183 {
											v219 = bsl_r(v182, add_r(v144, splat(1u32 as u32)), v144);
											(v143, v144) = (v182, v219);
											continue 'l25;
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
						v89 = mul_r(v39, splat(32u32 as u32));
						v91 = clt_r(v48, splat(32u32 as u32));
						v92 = bic_r(v9, v91);
						v93 = bsl_r(v92, splat(32u32 as u32), v48);
						v95 = sub_r(add_r(v89, v93), splat(1u32 as u32));
						v96 = a0.wrapping_add(51536u64);
						v99 = add64(splat64(v96 as u64), mul64(cat_w(v95, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v100 = ld_u32((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v9, v95), 4);
						v101 = (v30 as u32);
						v103 = cgt_r(v100, splat(v101 as u32));
						v104 = and_r(v9, v103);
						v105 = bic_r(v9, v103);
						v106 = ld_u32(base_on(&v104, 0u64.wrapping_add((v96 as u64))), ix_on(v104, v95), 4);
						{ let i = words1(v95); stj_u32(v9, bsl_r(v105, splat(0u32 as u32), sub_r(v106, splat(v101 as u32))), |j| ((0u64.wrapping_add((v96 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v110 = ld_u32((0u64.wrapping_add((v96 as u64))) as *const u8, ix_on(v9, v95), 4);
						v111 = ceq_r(v110, splat(0u32 as u32));
						v112 = v111;
						v113 = and_r(v9, v112);
						v114 = a0.wrapping_add(80u64);
						v116 = add64(splat64(v114 as u64), cat_w(v39, R([vdupq_n_u32(0); 1])));
						v117 = ld_u8(base_on(&v113, 0u64.wrapping_add((v114 as u64))), ix_on(v113, v39), 1);
						v121 = and_r(v111, cge_r(v93, v117));
						v122 = and_r(v9, v121);
						v123 = any(&v122);
						if v123 {
							v222 = i6d3f9cee8995952f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v122, a0, v39);
							{ let i = words1(v39); stj_u8(v122, v222, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7104cd93016b242(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v143: R<2>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v118: R<2>;
	let mut v150: bool;
	let mut v144: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v239: R<1>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v194: R<2>;
	let mut v182: R<2>;
	let mut v200: bool;
	let mut v195: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v226: R<2>;
	'b5: {
		v4 = k;
		v15 = fla(cx.fp as u64 + 1280, 24);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(a0 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v17 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words1(iota(0)); stj_u32(v4, a1, |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v19 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words1(iota(0)); stj_u32(v4, a2, |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v21 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v23 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
				v32 = v31;
				v33 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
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
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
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
			v55 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
			v56 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, splat64(0u64 as u64), splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(v87, v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v118 = bsl_w(v113, add64(v87, splat64(1u64 as u64)), v87);
										(v86, v87, v88) = (v113, v118, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v122 = ceq_r(v32, splat(1u32 as u32));
							v123 = and_r(v77, v122);
							v124 = bic_r(v77, v122);
							v125 = any(&v123);
							if v125 {
								v133 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v123, v15);
								v135 = shr64(v133, (1u64 as u32) % 64);
								v140 = eor_r(v135, sub64(R([vdupq_n_u32(0); 2]), and_r(v133, splat64(1u64 as u64))));
								(v146, v147, v148, v149) = (v123, splat64(0u64 as u64), splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v150 = any(&v146);
									if v150 {
										v152 = lt64(v147, v55);
										v153 = v152;
										v154 = and_r(v146, v153);
										v155 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v157 = and_r(v152, v155);
										v158 = and_r(v146, v157);
										v159 = any(&v158);
										if v159 {
											v162 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v158, v15);
											v166 = bsl_w(v158, add64(v148, v162), v148);
											v167 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v158, v15);
											v169 = v140;
											v174 = eq64(add64(v169, v166), a3);
											v175 = and_r(v158, v174);
											v176 = bsl_w(v175, v167, v149);
											v177 = bic_r(v158, v60);
											v178 = any(&v177);
											if v178 {
												v182 = bsl_w(v177, add64(v147, splat64(1u64 as u64)), v147);
												(v146, v147, v148, v149) = (v177, v182, v166, v176);
												continue 'l41;
											} else {
												v143 = v176;
												break 'b42;
											}
										} else {
											v143 = v149;
											break 'b42;
										}
									} else {
										v143 = v149;
										break 'b42;
									}
								}
							} else {
								v143 = v83;
								break 'b42;
							}
						}
						v144 = any(&v124);
						if v144 {
							'b58: {
								v186 = ceq_r(v32, splat(2u32 as u32));
								v187 = and_r(v124, v186);
								v188 = bic_r(v124, v186);
								v189 = any(&v187);
								if v189 {
									(v197, v198, v199) = (v187, splat64(0u64 as u64), v143);
									'l57: loop {
										v200 = any(&v197);
										if v200 {
											v202 = lt64(v198, v55);
											v203 = v202;
											v204 = and_r(v197, v203);
											v205 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v207 = and_r(v202, v205);
											v208 = and_r(v197, v207);
											v209 = any(&v208);
											if v209 {
												v212 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v208, v15);
												v213 = v212;
												v214 = ia8bbceab06a206ed(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v208, v15);
												v218 = eq64(v213, a3);
												v219 = and_r(v208, v218);
												v220 = bsl_w(v219, v214, v199);
												v221 = bic_r(v208, v60);
												v222 = any(&v221);
												if v222 {
													v226 = bsl_w(v221, add64(v198, splat64(1u64 as u64)), v198);
													(v197, v198, v199) = (v221, v226, v220);
													continue 'l57;
												} else {
													v194 = v220;
													break 'b58;
												}
											} else {
												v194 = v199;
												break 'b58;
											}
										} else {
											v194 = v199;
											break 'b58;
										}
									}
								} else {
									v194 = v143;
									break 'b58;
								}
							}
							v195 = orr_r(v60, v188);
							(v128, v129) = (v195, v194);
							break 'b38;
						} else {
							(v128, v129) = (v60, v143);
							break 'b38;
						}
					} else {
						(v128, v129) = (v60, v83);
						break 'b38;
					}
				}
				v130 = bic_r(v61, v128);
				v131 = any(&v130);
				if v131 {
					v229 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v231 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
					v232 = and_r(v130, v231);
					v233 = orr_r(v128, v232);
					v234 = bic_r(v130, v233);
					v235 = any(&v234);
					if v235 {
						(((a4 as u64)) as *mut u64).write_unaligned((l64(v129)[last(&v234)] as u64));
						v239 = bsl_r(v234, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v239;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `state_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia71553b6c81564f6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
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
							v32 = fla(cx.fp as u64 + 6656, 80);
							v33 = fla(cx.fp as u64 + 9216, 80);
							if4cf99c886564101(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, a0, v18);
							v35 = fla(cx.fp as u64 + 20992, 80);
							cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v28, 80);
							cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v28, 80);
							v38 = i0b0b84a57b819e47(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, v32, splat64(a2 as u64), splat(a3 as u32));
							v40 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
							v41 = and_r(v28, v40);
							v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v19);
							v43 = orr_r(v20, v41);
							v44 = bic_r(v28, v43);
							v45 = fla(cx.fp as u64 + 6708, 80);
							v46 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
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

/// `wv_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia72887ac01f266ac(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = i94f090434ceec21a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = i94f090434ceec21a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v20 = add_r(a5, splat(12u32 as u32));
		v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v20), 1);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `span_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia73195ae9b9a53b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v25: R<1>;
	let mut v20: R<2>;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v21 = (a4 as i64);
			v23 = lo::<1, 2>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v25 = v23;
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v25, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v27); stj_u32(v0, splat(a3 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wv_run_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia734765db6e80c3c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v20: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	v1 = k;
	v12 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v13 = i91d3d634c8e5dfaf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v12, a1);
	(v15, v16, v17) = (v1, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v15, v22), 1);
				v28 = and_r(clt_r(v16, v25), v17);
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					'b9: {
						v36 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
						v37 = and_r(v29, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v37, splat64(a2 as u64), a3, v16);
							v46 = i441e4226f1ccdb66(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v37, a0, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v16)))));
							v48 = bsl_r(v37, eq64(v41, v46), v17);
							v51 = v48;
							break 'b9;
						} else {
							v51 = v17;
							break 'b9;
						}
					}
					if v30 {
						v54 = bsl_r(v29, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17) = (v29, v54, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `wv_scans`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7406cc148ebb896(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v59: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v99: R<1>;
	'b3: {
		v2 = k;
		v15 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, a1), 1);
		v16 = cne_r(v15, splat(1u32 as u32));
		v18 = and_r(v16, cne_r(v15, splat(2u32 as u32)));
		v19 = v18;
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add_r(a1, splat(12u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v23), 1);
			v29 = bsl_r(v20, cne_r(and_r(v26, splat(255u32 as u32)), splat(255u32 as u32)), v18);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v18;
			break 'b3;
		}
	}
	'b6: {
		v33 = v32;
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(a1, splat(12u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v34, v37), 1);
			v44 = bsl_r(v34, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v32;
			break 'b6;
		}
	}
	'b10: {
		v48 = v47;
		v49 = and_r(v2, v48);
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			v53 = add_r(a1, splat(8u32 as u32));
			v56 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v53), 1);
			(v61, v62, v63, v64) = (v50, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v49);
			'l9: loop {
				'b15: {
					v65 = any(&v61);
					if v65 {
						v73 = clt_r(v62, v56);
						v74 = and_r(v61, v73);
						v75 = any(&v74);
						if v75 {
							v81 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v62))));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v74, v81), 1);
							v85 = ceq_r(v84, splat(2u32 as u32));
							v87 = orr_r(v85, ceq_r(v84, splat(4u32 as u32)));
							v90 = orr_r(v87, ceq_r(v84, splat(5u32 as u32)));
							v91 = and_r(v74, v90);
							v92 = bsl_r(v91, splat(if false { u32::MAX } else { 0 }), v63);
							v93 = orr_r(v64, v91);
							v94 = bic_r(v74, v93);
							v95 = any(&v94);
							if v95 {
								v99 = bsl_r(v94, add_r(v62, splat(1u32 as u32)), v62);
								(v61, v62, v63, v64) = (v94, v99, v92, v93);
								continue 'l9;
							} else {
								(v67, v68) = (v93, v92);
								break 'b15;
							}
						} else {
							(v67, v68) = (v64, v63);
							break 'b15;
						}
					} else {
						(v67, v68) = (v64, v63);
						break 'b15;
					}
				}
				v69 = bic_r(v50, v67);
				v70 = bsl_r(v69, splat(if true { u32::MAX } else { 0 }), v68);
				v59 = v70;
				break 'b10;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v59;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7492ef98b4f1ef4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7634401d329cc78(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v48: R<2>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i0a1cf56700405d1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = i57d3b5f9af46a0a7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = i7f34eb916a579056(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = i6d588046934a5d80(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `semi_change_semi_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7790d856b97b263(cx: Cx) {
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
	i7f11d6150efa2700(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7c0084833c636f9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v162: R<1>;
	'b5: {
		v5 = k;
		v17 = (l64(a0)[first(&v5)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = (l64(a2)[first(&v5)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v5, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i38d8e66992ee72fd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
			v31 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(44u32 as u32));
			v32 = and_r(v5, v31);
			v33 = bic_r(v5, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = fla(cx.fp as u64 + 768, 24);
					v41 = fla(cx.fp as u64 + 1536, 24);
					v42 = (l64(a0)[first(&v33)] as u64);
					v44 = eq64(a0, splat64(v42 as u64));
					v45 = bic_r(v33, v44);
					v46 = any(&v45);
					if v46 {
						ib9b709be91b04ab6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, a1);
						v50 = fla(cx.fp as u64 + 5632, 24);
						cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5632), iota(0), 24), &v33, 24);
						break 'b8;
					} else {
						i29e2361250ad808e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, v42, a1);
						v54 = fla(cx.fp as u64 + 5632, 24);
						cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5632), iota(0), 24), &v33, 24);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v33, 24);
				v58 = fla(cx.fp as u64 + 776, 24);
				v59 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
				v60 = fla(cx.fp as u64 + 780, 24);
				v61 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v62 = clt_r(v59, v61);
				v63 = v62;
				v64 = and_r(v33, v63);
				v65 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v66 = cat_w(v59, R([vdupq_n_u32(0); 1]));
				v68 = lda_u8(add64(v65, v66), v64);
				v71 = and_r(v62, ceq_r(v68, splat((45i64 as i32) as u32)));
				v72 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v73 = clt_r(v59, v72);
				v74 = v73;
				v75 = and_r(v33, v74);
				v76 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v78 = lda_u8(add64(v76, v66), v75);
				v80 = ceq_r(v78, splat((45i64 as i32) as u32));
				v81 = v80;
				v82 = bic_r(v75, v81);
				v83 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
				v85 = lda_u8(add64(v83, v66), v82);
				v90 = and_r(v73, orr_r(v80, ceq_r(v85, splat((43i64 as i32) as u32))));
				v91 = and_r(v33, v90);
				v93 = bsl_r(v91, add_r(v59, splat(1u32 as u32)), v59);
				v94 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
				v96 = ceq_r(v93, v94);
				v97 = and_r(v33, v96);
				v98 = orr_r(v32, v97);
				v99 = bic_r(v33, v98);
				v100 = any(&v99);
				if v100 {
					v102 = v71;
					v103 = bic_r(v99, v102);
					v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
					(v107, v108, v109, v110, v111) = (v99, v93, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v98);
					'l11: loop {
						'b16: {
							v112 = any(&v107);
							if v112 {
								v120 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
								v122 = clt_r(v108, v120);
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v127 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
									v130 = lda_u8(add64(v127, cat_w(v108, R([vdupq_n_u32(0); 1]))), v123);
									v132 = sub_r(v130, splat(48u32 as u32));
									v133 = cgt_r(v132, splat(9u32 as u32));
									v134 = v133;
									v135 = bic_r(v123, v134);
									v136 = cat_w(v132, R([vdupq_n_u32(0); 1]));
									v137 = sub64(v104, v136);
									v141 = orr_r(v133, lt64(({ let w0 = l64(v137); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
									v142 = and_r(v123, v141);
									v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v110);
									v144 = orr_r(v111, v142);
									v145 = bic_r(v123, v144);
									v148 = bsl_w(v145, add64(mul64(v109, splat64(10u64 as u64)), v136), v109);
									v149 = any(&v145);
									if v149 {
										v153 = bsl_r(v145, add_r(v108, splat(1u32 as u32)), v108);
										(v107, v108, v109, v110, v111) = (v145, v153, v148, v143, v144);
										continue 'l11;
									} else {
										(v114, v115, v116) = (v144, v148, v143);
										break 'b16;
									}
								} else {
									(v114, v115, v116) = (v111, v109, v110);
									break 'b16;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b16;
							}
						}
						v117 = bic_r(v99, v114);
						v118 = any(&v117);
						if v118 {
							v156 = bic_r(v117, v102);
							v158 = sub64(splat64(0u64 as u64), v115);
							sta_u64(a2, v117, bsl_w(v156, v115, v158));
							v162 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
							v38 = v162;
							break 'b5;
						} else {
							v38 = v116;
							break 'b5;
						}
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = if08dd95df65f4c7d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v17, a1, v21);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7c3696e263a71d5(cx: Cx) {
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
	i4b6bf99a1ffb0df4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia81e598fd0e9409a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v9: R<1>;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	v9 = k;
	v29 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v32 = fla(cx.fp as u64 + 7424, 104);
	{ let i = words1(iota(0)); stj_u64(v9, splat64(a0 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 10752, 216);
	v35 = fla(cx.fp as u64 + 17664, 216);
	ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v9, a1);
	v37 = fla(cx.fp as u64 + 45568, 216);
	cpy(at((cx.fp as u64 + 17664), iota(0), 216), at((cx.fp as u64 + 45568), iota(0), 216), &v9, 216);
	cpy(at((cx.fp as u64 + 10752), iota(0), 216), at((cx.fp as u64 + 17664), iota(0), 216), &v9, 216);
	v40 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	v41 = fla(cx.fp as u64 + 10760, 216);
	v42 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	v44 = mul_r(add_r(v40, v42), a2);
	v45 = (!63u32);
	v47 = ((383u32 & v45)).wrapping_add(4194304u32);
	v50 = v29.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	v51 = fla(cx.fp as u64 + 7432, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v47 as u32), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v56 = (v47.wrapping_add(8u32.wrapping_mul(v29)).wrapping_add(63u32) & v45);
	v57 = fla(cx.fp as u64 + 7436, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v56 as u32), |j| (((cx.fp as u64 + 7436)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v63 = (v56.wrapping_add(8u32.wrapping_mul(v50.wrapping_add(1u32))).wrapping_add(63u32) & v45);
	v64 = fla(cx.fp as u64 + 7440, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v63 as u32), |j| (((cx.fp as u64 + 7440)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v72 = (v63.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v29.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v45);
	v73 = fla(cx.fp as u64 + 7444, 104);
	{ let i = words1(iota(0)); stj_u32(v9, splat(v72 as u32), |j| (((cx.fp as u64 + 7444)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v78 = and_r(add_r(add_r(splat(v72 as u32), mul_r(splat(8u32 as u32), v44)), splat(63u32 as u32)), splat(v45 as u32));
	v79 = fla(cx.fp as u64 + 7448, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v78, |j| (((cx.fp as u64 + 7448)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v81 = mul_r(splat(4u32 as u32), v44);
	v84 = and_r(add_r(add_r(v78, v81), splat(63u32 as u32)), splat(v45 as u32));
	v85 = fla(cx.fp as u64 + 7452, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v84, |j| (((cx.fp as u64 + 7452)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v89 = and_r(add_r(add_r(v84, v81), splat(63u32 as u32)), splat(v45 as u32));
	v90 = fla(cx.fp as u64 + 7488, 104);
	{ let i = words1(iota(0)); stj_u32(v9, a2, |j| (((cx.fp as u64 + 7488)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v92 = fla(cx.fp as u64 + 7492, 104);
	v94 = (((v31.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v9, splat(v94 as u32), |j| (((cx.fp as u64 + 7492)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v96 = fla(cx.fp as u64 + 7496, 104);
	v98 = (((v31.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v9, splat(v98 as u32), |j| (((cx.fp as u64 + 7496)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v100 = fla(cx.fp as u64 + 7500, 104);
	v101 = fla(cx.fp as u64 + 10764, 216);
	v102 = ld_u32(((cx.fp as u64 + 10764)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v102, |j| (((cx.fp as u64 + 7500)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v104 = fla(cx.fp as u64 + 7504, 104);
	v105 = ld_u32(((cx.fp as u64 + 10760)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v105, |j| (((cx.fp as u64 + 7504)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v107 = fla(cx.fp as u64 + 7508, 104);
	v108 = ld_u32(((cx.fp as u64 + 10752)) as *const u8, iota(0), 216);
	{ let i = words1(iota(0)); stj_u32(v9, v108, |j| (((cx.fp as u64 + 7508)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v110 = fla(cx.fp as u64 + 7512, 104);
	v111 = add_r(a2, splat(128u32 as u32));
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(sub_r(v111, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7512)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v115 = fla(cx.fp as u64 + 7516, 104);
	{ let i = words1(iota(0)); stj_u32(v9, R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-7)))), |j| (((cx.fp as u64 + 7516)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v118 = fla(cx.fp as u64 + 7520, 104);
	v119 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v121 = ceq_r(v119, splat(2u32 as u32));
	v122 = bic_r(v9, v121);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v122, splat(1u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64 + 7520)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v128 = fla(cx.fp as u64 + 7524, 104);
	v129 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v131 = ceq_r(v129, splat(0u32 as u32));
	v132 = bic_r(v9, v131);
	v133 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v134 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	{ let i = words1(iota(0)); stj_u32(v9, bsl_r(v132, add_r(v133, mul_r(splat(2u32 as u32), v134)), splat(0u32 as u32)), |j| (((cx.fp as u64 + 7524)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v139 = ld_u32(((cx.fp as u64 + 7496)) as *const u8, iota(0), 104);
	v141 = ceq_r(v139, splat(2u32 as u32));
	v142 = and_r(v9, v141);
	v143 = bic_r(v9, v141);
	v144 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v145 = mul_r(splat(2u32 as u32), v144);
	v146 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v147 = mul_r(v145, v146);
	v148 = ld_u32(((cx.fp as u64 + 7492)) as *const u8, iota(0), 104);
	v149 = mul_r(splat(4u32 as u32), v148);
	v150 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v153 = bsl_r(v143, add_r(v149, mul_r(splat(6u32 as u32), v150)), v147);
	v154 = fla(cx.fp as u64 + 7460, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v89, |j| (((cx.fp as u64 + 7460)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v156 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v157 = mul_r(splat(384u32 as u32), v156);
	v158 = ld_u32(((cx.fp as u64 + 7512)) as *const u8, iota(0), 104);
	v162 = and_r(add_r(add_r(v89, mul_r(v157, v158)), splat(63u32 as u32)), splat(v45 as u32));
	v163 = fla(cx.fp as u64 + 7464, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v162, |j| (((cx.fp as u64 + 7464)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v165 = ld_u32(((cx.fp as u64 + 7524)) as *const u8, iota(0), 104);
	v166 = mul_r(splat(768u32 as u32), v165);
	v167 = ld_u32(((cx.fp as u64 + 7520)) as *const u8, iota(0), 104);
	v171 = and_r(add_r(add_r(v162, mul_r(v166, v167)), splat(63u32 as u32)), splat(v45 as u32));
	v172 = fla(cx.fp as u64 + 7468, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v171, |j| (((cx.fp as u64 + 7468)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v174 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v175 = mul_r(splat(128u32 as u32), v174);
	v176 = ld_u32(((cx.fp as u64 + 7516)) as *const u8, iota(0), 104);
	v180 = and_r(add_r(add_r(v171, mul_r(v175, v176)), splat(63u32 as u32)), splat(v45 as u32));
	v181 = fla(cx.fp as u64 + 7472, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v180, |j| (((cx.fp as u64 + 7472)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v183 = ld_u32(((cx.fp as u64 + 7500)) as *const u8, iota(0), 104);
	v187 = and_r(add_r(add_r(v180, mul_r(splat(256u32 as u32), v183)), splat(63u32 as u32)), splat(v45 as u32));
	v188 = fla(cx.fp as u64 + 7476, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v187, |j| (((cx.fp as u64 + 7476)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v190 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v191 = mul_r(splat(4u32 as u32), v190);
	v196 = and_r(add_r(add_r(v187, mul_r(v191, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v45 as u32));
	v197 = fla(cx.fp as u64 + 7480, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v196, |j| (((cx.fp as u64 + 7480)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v199 = ld_u32(((cx.fp as u64 + 7504)) as *const u8, iota(0), 104);
	v204 = and_r(add_r(add_r(v196, mul_r(mul_r(splat(8u32 as u32), v199), a2)), splat(63u32 as u32)), splat(v45 as u32));
	v205 = fla(cx.fp as u64 + 7484, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v204, |j| (((cx.fp as u64 + 7484)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v207 = add_r(v204, splat(64u32 as u32));
	v211 = and_r(add_r(add_r(v207, mul_r(splat(32u32 as u32), v153)), splat(63u32 as u32)), splat(v45 as u32));
	v212 = fla(cx.fp as u64 + 7456, 104);
	{ let i = words1(iota(0)); stj_u32(v9, v211, |j| (((cx.fp as u64 + 7456)).wrapping_add(i[j] as u64 * 104)) as *mut u8); }
	v214 = fla(cx.fp as u64 + 26112, 104);
	cpy(at((cx.fp as u64 + 26112), iota(0), 104), at((cx.fp as u64 + 7424), iota(0), 104), &v9, 104);
	return ;
}

/// `po_close`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8200e6bd4e4476a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v49: u64;
	let mut v50: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: u64;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v152: R<1>;
	let mut v91: R<2>;
	let mut v92: u64;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v114: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v149: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v20, v21, v22) = (v4, v10, splat(if v16 { u32::MAX } else { 0 }));
	'l1: loop {
		(v24, v25, v26, v27, v28) = (v20, splat(0u32 as u32), v21, v22, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v29 = any(&v24);
				if v29 {
					v44 = clt_r(v25, splat(v18 as u32));
					v45 = and_r(v24, v44);
					v46 = any(&v45);
					if v46 {
						'b14: {
							v49 = (((a2 as u64)) as *const u64).read_unaligned();
							v50 = cat_w(v25, R([vdupq_n_u32(0); 1]));
							v54 = ne64(and_r(shrv64(splat64(v49 as u64), and_r(lo::<1, 2>(v50), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
							v55 = and_r(v45, v54);
							v56 = bic_r(v45, v55);
							v57 = bic_r(v56, v26);
							v58 = any(&v57);
							if v58 {
								'b15: {
									v61 = (((a2 as u64)) as *const u64).read_unaligned();
									v62 = fla(cx.fp as u64 + 10240, 4);
									v63 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v57, splat64(a0 as u64), splat64(a1 as u64), v25, splat64(v61 as u64), v62);
									v64 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10240)) as *const u32).add(8 * r))));
									v65 = ceq_r(v64, splat(0u32 as u32));
									v66 = v65;
									v67 = bic_r(v57, v66);
									v68 = any(&v67);
									if v68 {
										v77 = (((a2 as u64)) as *const u64).read_unaligned();
										v78 = i3627658264abfa90(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v67, a0, a1, v25, v77);
										v80 = bsl_r(v67, ceq_r(v78, R([vdupq_n_u32(0); 1])), v65);
										v83 = v80;
										break 'b15;
									} else {
										v83 = v65;
										break 'b15;
									}
								}
								v84 = v83;
								v85 = and_r(v57, v84);
								v86 = orr_r(v55, v85);
								v87 = bic_r(v57, v86);
								v88 = bic_r(v87, v26);
								v89 = any(&v88);
								if v89 {
									v91 = fla(cx.fp as u64 + 10496, 48);
									v92 = (((a2 as u64)) as *const u64).read_unaligned();
									v93 = fla(cx.fp as u64 + 12032, 48);
									i75b13ca2a3ac73d9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v88, a0, a1, v25, v92);
									v95 = fla(cx.fp as u64 + 28672, 48);
									cpy(at((cx.fp as u64 + 12032), iota(0), 48), at((cx.fp as u64 + 28672), iota(0), 48), &v88, 48);
									cpy(at((cx.fp as u64 + 10496), iota(0), 48), at((cx.fp as u64 + 12032), iota(0), 48), &v88, 48);
									v98 = fla(cx.fp as u64 + 10540, 48);
									v99 = ld_u32(((cx.fp as u64 + 10540)) as *const u8, iota(0), 48);
									v101 = ceq_r(v99, splat(0u32 as u32));
									v102 = and_r(v88, v101);
									v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v27);
									v104 = orr_r(v26, v102);
									v105 = bic_r(v88, v86);
									v106 = bic_r(v105, v104);
									v107 = any(&v106);
									if v107 {
										'b24: {
											v110 = (((a3 as u64)) as *const u64).read_unaligned();
											v111 = (((a4 as u64)) as *const u64).read_unaligned();
											v112 = i8136d49333359738(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v106, v91, splat64(v110 as u64), splat64(v111 as u64));
											(((a3 as u64)) as *mut u64).write_unaligned((l64(v112)[last(&v106)] as u64));
											v114 = (((a4 as u64)) as *const u64).read_unaligned();
											v115 = fla(cx.fp as u64 + 10504, 48);
											v116 = ld_u64(((cx.fp as u64 + 10504)) as *const u8, iota(0), 48);
											v117 = (v114 <= 4294967295u64);
											if v117 {
												v121 = bsl_r(v106, ge64(splat64(4294967295u64 as u64), v116), splat(if v117 { u32::MAX } else { 0 }));
												v124 = v121;
												break 'b24;
											} else {
												v124 = splat(if v117 { u32::MAX } else { 0 });
												break 'b24;
											}
										}
										'b27: {
											v125 = v124;
											v126 = and_r(v106, v125);
											v128 = shr64(mul64(splat64(v114 as u64), v116), (16u64 as u32) % 64);
											v129 = bic_r(v106, v86);
											v130 = bic_r(v129, v126);
											v131 = any(&v130);
											if v131 {
												v134 = ge64(splat64(v114 as u64), v116);
												v135 = bic_r(v130, v134);
												v136 = bsl_w(v135, v116, splat64(v114 as u64));
												v137 = bsl_w(v135, splat64(v114 as u64), v116);
												v139 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v130, shr64(v136, (16u64 as u32) % 64), v137);
												v140 = bsl_w(v130, v139, v128);
												v143 = v140;
												break 'b27;
											} else {
												v143 = v128;
												break 'b27;
											}
										}
										(((a4 as u64)) as *mut u64).write_unaligned((l64(v143)[last(&v106)] as u64));
										v145 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v50), splat(63)));
										v146 = (((a2 as u64)) as *const u64).read_unaligned();
										(((a2 as u64)) as *mut u64).write_unaligned((l64(orr_r(splat64(v146 as u64), v145))[last(&v106)] as u64));
										v149 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v28);
										(v71, v72, v73) = (v104, v103, v149);
										break 'b14;
									} else {
										(v71, v72, v73) = (v104, v103, v28);
										break 'b14;
									}
								} else {
									(v71, v72, v73) = (v26, v27, v28);
									break 'b14;
								}
							} else {
								(v71, v72, v73) = (v26, v27, v28);
								break 'b14;
							}
						}
						v74 = bic_r(v45, v71);
						v75 = any(&v74);
						if v75 {
							v152 = bsl_r(v74, add_r(v25, splat(1u32 as u32)), v25);
							(v24, v25, v26, v27, v28) = (v74, v152, v71, v72, v73);
							continue 'l2;
						} else {
							(v31, v32, v33) = (v71, v73, v72);
							break 'b7;
						}
					} else {
						(v31, v32, v33) = (v26, v28, v27);
						break 'b7;
					}
				} else {
					(v31, v32, v33) = (v26, v28, v27);
					break 'b7;
				}
			}
			v34 = bic_r(v20, v31);
			v36 = ceq_r(v32, R([vdupq_n_u32(0); 1]));
			v37 = and_r(v34, v36);
			v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v33);
			v39 = orr_r(v31, v37);
			v40 = bic_r(v20, v39);
			v41 = any(&v40);
			if v41 {
				(v20, v21, v22) = (v40, v39, v38);
				continue 'l1;
			} else {
				return v38;
			}
		}
	}
}

/// `po_price`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8591ffb4c0d9920(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v211: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v24 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v28 = fla(cx.fp as u64 + 9472, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 9480, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v32 = fla(cx.fp as u64 + 9488, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v34 = fla(cx.fp as u64 + 9496, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v36 = fla(cx.fp as u64 + 9504, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v38 = fla(cx.fp as u64 + 9512, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 9516, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v42 = i1a44ac13c0ace3af(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v43 = fla(cx.fp as u64 + 11264, 4);
		v44 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v43);
		v45 = v26.wrapping_add(1448u32);
		v47 = add_r(splat(v45 as u32), mul_r(splat(4u32 as u32), a2));
		v50 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v47), 1);
		v51 = ceq_r(v50, v44);
		v52 = v26.wrapping_add(936u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(8u32 as u32), a2));
		v57 = ld_u64((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v54), 1);
		v58 = i8a0190de4c15ab42(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v59 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
		v60 = v59;
		v61 = and_r(v3, v60);
		v62 = any(&v61);
		if v62 {
			v64 = i0baa9cefb09ac45c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v61, a0, a1, a2);
			v66 = (((v27.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v69 = bsl_r(v61, eq64(v64, splat64(((v66 as i64)) as u64)), v59);
			v72 = v69;
			break 'b3;
		} else {
			v72 = v59;
			break 'b3;
		}
	}
	'b6: {
		v73 = v72;
		v74 = and_r(v3, v73);
		v75 = any(&v74);
		if v75 {
			{ let i = words1(iota(0)); stj_u32(v74, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v78 = v51;
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v78);
			v82 = lt64(v57, splat64(65536u64 as u64));
			v83 = bic_r(v79, v82);
			{ let i = words1(iota(0)); stj_u64(v74, bsl_w(v80, splat64(65536u64 as u64), bsl_w(v83, splat64(65536u64 as u64), v57)), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v74, orr_r(bsl_r(v80, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v90 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v74, v90, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v92 = fla(cx.fp as u64 + 14336, 48);
			cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v74, 48);
			v96 = v74;
			break 'b6;
		} else {
			v96 = v15;
			break 'b6;
		}
	}
	v97 = bic_r(v3, v96);
	v98 = any(&v97);
	if v98 {
		'b11: {
			v100 = fla(cx.fp as u64 + 12544, 4);
			v101 = fla(cx.fp as u64 + 12800, 4);
			v102 = i09ee20f8e32a922f(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v97, splat64(a0 as u64), splat64(a1 as u64), a2, v100, v101);
			v103 = ceq_r(v102, splat(4294967295u32 as u32));
			v104 = v103;
			v105 = and_r(v97, v104);
			v106 = any(&v105);
			if v106 {
				v109 = i0331758f8d96f994(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, a0, a1, a2);
				v110 = i1a44ac13c0ace3af(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, a0, a1, a2);
				v111 = idd26548d97743222(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, v27, v109, v110);
				v113 = bsl_r(v105, cne_r(v111, splat(4294967295u32 as u32)), v103);
				v116 = v113;
				break 'b11;
			} else {
				v116 = v103;
				break 'b11;
			}
		}
		v117 = v116;
		v118 = and_r(v97, v117);
		v119 = fla(cx.fp as u64 + 14336, 48);
		cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v118, 48);
		v121 = orr_r(v96, v118);
		v122 = bic_r(v97, v121);
		v123 = any(&v122);
		if v123 {
			'b18: {
				v125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
				v127 = cne_r(v125, splat(4294967295u32 as u32));
				v128 = and_r(v122, v127);
				v129 = bic_r(v122, v127);
				v130 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
				v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12544)) as *const u32).add(8 * r))));
				v132 = bsl_r(v129, v131, v130);
				v133 = fla(cx.fp as u64 + 11520, 4);
				v134 = i8e9b3ea99df132b5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, v42, v44, v133);
				{ let i = words1(iota(0)); stj_u32(v122, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v136 = i17a804dd78011730(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, a0, v132, 0u64, 0u32);
				{ let i = words1(iota(0)); stj_u64(v122, v136, |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v138 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
				v140 = iee5ec6016a56228a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, splat64(a0 as u64), v132, v134, v138, add64(v28, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v122, v140, |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v142 = i8a0190de4c15ab42(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, a0, a1, a2);
				v144 = ceq_r(v142, R([vdupq_n_u32(0); 1]));
				v145 = and_r(v122, v144);
				v146 = any(&v145);
				if v146 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v145, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v145, splat(5u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v151 = v51;
						v152 = and_r(v145, v151);
						v153 = any(&v152);
						if v153 {
							v161 = lt64(v57, splat64(65536u64 as u64));
							v162 = bic_r(v152, v161);
							{ let i = words1(iota(0)); stj_u64(v152, bsl_w(v162, splat64(65536u64 as u64), v57), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v152, splat(7u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v168 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v145, orr_r(v168, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v171 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v145, v171, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v145, 48);
					v174 = orr_r(v121, v145);
					v156 = v174;
					break 'b18;
				} else {
					v156 = v121;
					break 'b18;
				}
			}
			v157 = bic_r(v122, v156);
			v158 = any(&v157);
			if v158 {
				'b26: {
					v176 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 48);
					v177 = fla(cx.fp as u64 + 13568, 4);
					v178 = ibe18cd6280ab1334(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v157, splat64(a0 as u64), splat64(a1 as u64), a2, v132, v44, v176, v177);
					v179 = v51;
					v180 = bic_r(v157, v179);
					{ let i = words1(iota(0)); stj_u64(v157, bsl_w(v180, v178, v57), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v183 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13568)) as *const u32).add(8 * r))));
					{ let i = words1(iota(0)); stj_u32(v157, bsl_r(v180, v183, splat(7u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
					v188 = cne_r(v186, splat(0u32 as u32));
					v189 = and_r(v157, v188);
					v190 = any(&v189);
					if v190 {
						'b27: {
							v193 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
							v195 = lt64(splat64(65536u64 as u64), v193);
							v196 = and_r(v189, v195);
							v197 = any(&v196);
							if v197 {
								{ let i = words1(iota(0)); stj_u64(v196, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v211 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v189, orr_r(v211, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v200 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v157, v200, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
					v204 = cne_r(v202, splat(0u32 as u32));
					v205 = bic_r(v157, v204);
					v206 = any(&v205);
					if v206 {
						v215 = i88e9b31af68cf859(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v205, a0, a1, a2, a3, v178);
						v216 = bsl_w(v205, v215, splat64(18446744073709551615u64 as u64));
						v219 = v216;
						break 'b30;
					} else {
						v219 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v221 = ne64(v219, splat64(18446744073709551615u64 as u64));
					v222 = and_r(v157, v221);
					v223 = any(&v222);
					if v223 {
						{ let i = words1(iota(0)); stj_u64(v222, v219, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v157, 48);
				return ;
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

