//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `layer_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if20871e5a93d6e5a(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v12: i64;
	let mut v14: R<1>;
	let mut v20: R<2>;
	v3 = k;
	v8 = lda_u64(a0, v3);
	v9 = lda_u64(a0, v3);
	v12 = (((112u32 & ((!7u32)))) as i64);
	v14 = lda_u32(add64(v9, splat64(112u64 as u64)), v3);
	v20 = add64(v8, cat_w((lo::<1, 2>(add64(splat64(v12 as u64), mul64(sx64(v14), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
	return add64(v20, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if296f102301ba4a5(cx: Cx) {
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
	id7f96a1f33cfe37d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if29ddccabea83bbb(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v45 = and_r(a1, splat(4095u32 as u32));
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i94465439238c568a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v44, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = mul_r(splat(2u32 as u32), v44);
			v59 = i94465439238c568a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(v55, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v64 = i94465439238c568a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, add64(splat64(v43 as u64), cat_w(mul_r(add_r(v55, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v45);
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2b0216478bd9577(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v13: R<1>;
	let mut v29: u32;
	let mut v32: u64;
	let mut v42: i32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<2>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v249: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v251: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: u64;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v547: bool;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v337: R<1>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v374: bool;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v529: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v382: u32;
	let mut v383: R<2>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v437: R<2>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v445: R<2>;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v466: R<1>;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v525: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v487: R<2>;
	let mut v510: R<2>;
	let mut v511: u32;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v488: R<2>;
	let mut v489: u32;
	let mut v490: R<2>;
	let mut v497: R<1>;
	let mut v501: R<1>;
	let mut v521: R<1>;
	v13 = k;
	v29 = 0u32;
	v32 = 0u64;
	v42 = 0i32;
	v44 = (l64(a0)[first(&v13) & 7] as u64);
	v46 = eq64(a0, splat64(v44 as u64));
	v47 = bic_r(v13, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla((cx.fp as u64).wrapping_add(512), 80);
			v51 = fla((cx.fp as u64).wrapping_add(3072), 80);
			if v48 {
				i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				v56 = fla((cx.fp as u64).wrapping_add(17408), 80);
				cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
				break 'b5;
			} else {
				i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v44, a1);
				v60 = fla((cx.fp as u64).wrapping_add(17408), 80);
				cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
				break 'b5;
			}
		}
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(512), iota(0), 80), &v13, 80);
		sta_u32(add64(a0, splat64(308u64 as u64)), v13, a1);
		v68 = add64(a0, splat64(312u64 as u64));
		v69 = fla((cx.fp as u64).wrapping_add(564), 80);
		v70 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
		sta_u32(v68, v13, v70);
		v72 = add64(a0, splat64(324u64 as u64));
		v73 = fla((cx.fp as u64).wrapping_add(556), 80);
		v74 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		sta_u32(v72, v13, v74);
		v76 = add64(a0, splat64(328u64 as u64));
		v77 = fla((cx.fp as u64).wrapping_add(560), 80);
		v78 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		sta_u32(v76, v13, v78);
		v80 = add64(a0, splat64(316u64 as u64));
		sta_u32(v80, v13, splat(2u32 as u32));
		v82 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		v83 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		v84 = ceq_r(v82, v83);
		v85 = v84;
		v86 = bic_r(v13, v85);
		v87 = add64(a0, splat64(300u64 as u64));
		v88 = lda_u32(v87, v86);
		v91 = orr_r(v84, ceq_r(v88, splat(0u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b12: {
				v96 = fla((cx.fp as u64).wrapping_add(576), 80);
				v97 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v98 = v97;
				v99 = and_r(v93, v98);
				v100 = any(&v99);
				if v100 {
					'b13: {
						v103 = add64(a0, splat64(280u64 as u64));
						v104 = lda_u64(v103, v99);
						v109 = clt_r(and_r((lo::<1, 2>(shr64(v104, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
						v110 = and_r(v99, v109);
						v111 = bic_r(v99, v109);
						v112 = any(&v110);
						if v112 {
							v119 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v120 = lda_u64(v103, v110);
							v128 = lda_u64(add64(v119, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v120, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
							v131 = v128;
							break 'b13;
						} else {
							v131 = splat64(v32 as u64);
							break 'b13;
						}
					}
					v132 = bsl_w(v111, splat64(0u64 as u64), v131);
					v134 = eq64(v132, splat64(0u64 as u64));
					v135 = and_r(v99, v134);
					v136 = orr_r(v92, v135);
					v137 = bic_r(v99, v136);
					v138 = any(&v137);
					if v138 {
						v140 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v142 = lda_u32(add64(v140, splat64(632u64 as u64)), v137);
						sta_u32(v80, v137, splat(3u32 as u32));
						v144 = add64(a0, splat64(344u64 as u64));
						v146 = v132;
						sta_u64(v144, v137, mul64(shr64(add64(add64(v146, mul64(splat64(4u64 as u64), add64(cat_w(v142, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
						v155 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v156 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v137, a0, 0u32);
						v169 = lda_u32(add64(v155, add64(v132, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v156, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v142)), R([vdupq_n_u32(0); 1])))), v137);
						sta_u32(v72, v137, v169);
						sta_u32(v76, v137, splat(0u32 as u32));
						v172 = orr_r(v136, v137);
						v115 = v172;
						break 'b12;
					} else {
						v115 = v136;
						break 'b12;
					}
				} else {
					v115 = v92;
					break 'b12;
				}
			}
			v116 = bic_r(v93, v115);
			v117 = any(&v116);
			if v117 {
				'b20: {
					v175 = ia51128629ca0c792(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v116, a0, a1);
					v177 = ceq_r(v175, R([vdupq_n_u32(0); 1]));
					v178 = and_r(v116, v177);
					v179 = any(&v178);
					if v179 {
						v182 = lda_u32(v72, v178);
						sta_u32(v76, v178, v182);
						v184 = orr_r(v115, v178);
						v187 = v184;
						break 'b20;
					} else {
						v187 = v115;
						break 'b20;
					}
				}
				v188 = bic_r(v116, v187);
				v189 = any(&v188);
				if v189 {
					(v193, v194, v195) = (v188, splat(0u32 as u32), splat(v29 as u32));
					'l23: loop {
						'b28: {
							v196 = any(&v193);
							if v196 {
								'b29: {
									v198 = lda_u32(v87, v193);
									v199 = clt_r(v194, v198);
									v200 = v199;
									v201 = and_r(v193, v200);
									v202 = fla((cx.fp as u64).wrapping_add(568), 80);
									v203 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
									v205 = and_r(v199, clt_r(v194, v203));
									v206 = v205;
									v207 = and_r(v193, v206);
									v208 = any(&v207);
									if v208 {
										v211 = fla((cx.fp as u64).wrapping_add(536), 80);
										v212 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
										v215 = lda_u8(add64(v212, cat_w(v194, R([vdupq_n_u32(0); 1]))), v207);
										v216 = v215;
										v218 = lda_u64(add64(a0, splat64(280u64 as u64)), v207);
										v224 = bsl_r(v207, and_r((lo::<1, 2>(shrv64(v218, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v194), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v195);
										v226 = bsl_r(v207, ceq_r(v216, v224), v205);
										(v229, v230) = (v226, v224);
										break 'b29;
									} else {
										(v229, v230) = (v205, v195);
										break 'b29;
									}
								}
								v231 = v229;
								v232 = and_r(v193, v231);
								v233 = any(&v232);
								if v233 {
									v236 = bsl_r(v232, add_r(v194, splat(1u32 as u32)), v194);
									v237 = bic_r(v232, v187);
									(v193, v194, v195) = (v237, v236, v230);
									continue 'l23;
								} else {
									(v240, v241, v242, v243, v244, v245, v246, v247, v248) = (v188, splat(0u32 as u32), splat(v29 as u32), v187, splat(v29 as u32), splat(v29 as u32), splat(v42 as u32), splat(v29 as u32), splat(v29 as u32));
									break 'b28;
								}
							} else {
								(v240, v241, v242, v243, v244, v245, v246, v247, v248) = (v188, splat(0u32 as u32), splat(v29 as u32), v187, splat(v29 as u32), splat(v29 as u32), splat(v42 as u32), splat(v29 as u32), splat(v29 as u32));
								break 'b28;
							}
						}
						'l28: loop {
							'b36: {
								v249 = any(&v240);
								if v249 {
									v255 = clt_r(v241, splat(2u32 as u32));
									v256 = v255;
									v257 = and_r(v240, v256);
									v258 = lda_u32(v87, v257);
									v261 = and_r(v255, clt_r(v194, v258));
									v262 = and_r(v240, v261);
									v263 = any(&v262);
									if v263 {
										'b43: {
											v266 = ceq_r(v241, splat(1u32 as u32));
											v267 = v266;
											v268 = and_r(v262, v267);
											v269 = lda_u32(v87, v268);
											v271 = and_r(v266, ceq_r(v269, splat(1u32 as u32)));
											v272 = v271;
											v273 = and_r(v262, v272);
											v274 = fla((cx.fp as u64).wrapping_add(544), 80);
											v275 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
											v277 = and_r(v271, ne64(v275, splat64(0u64 as u64)));
											v278 = v277;
											v279 = and_r(v262, v278);
											v280 = fla((cx.fp as u64).wrapping_add(552), 80);
											v281 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
											v284 = and_r(v277, cne_r(v281, splat(2u32 as u32)));
											v285 = and_r(v262, v284);
											v286 = any(&v285);
											if v286 {
												v289 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
												v291 = lda_u64(add64(a0, splat64(280u64 as u64)), v285);
												v295 = bsl_r(v285, and_r((lo::<1, 2>(shr64(v291, (0u64 as u32) % 64))), splat(15u32 as u32)), v242);
												v296 = i305a11956aef805d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v285, v289, v295);
												v298 = ne64(v296, splat64(0u64 as u64));
												v299 = and_r(v285, v298);
												v300 = any(&v299);
												if v300 {
													'b51: {
														v308 = fla((cx.fp as u64).wrapping_add(6400), 8);
														v309 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, a0, 0u32);
														v310 = fla((cx.fp as u64).wrapping_add(6656), 8);
														v311 = (l64(v296)[first(&v299) & 7] as u64);
														v313 = eq64(v296, splat64(v311 as u64));
														v314 = bic_r(v299, v313);
														v315 = any(&v314);
														if v315 {
															i5b8ade5643521c38(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, v296, v309);
															v319 = fla((cx.fp as u64).wrapping_add(10240), 8);
															cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v299, 8);
															break 'b51;
														} else {
															ic248586a78de351c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v299, v311, v309);
															v323 = fla((cx.fp as u64).wrapping_add(10240), 8);
															cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v299, 8);
															break 'b51;
														}
													}
													cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v299, 8);
													sta_u32(v80, v299, splat(5u32 as u32));
													v328 = add64(a0, splat64(336u64 as u64));
													v330 = add64(v296, splat64(136u64 as u64));
													v331 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
													v333 = sub64(v330, v331);
													sta_u32(v328, v299, (lo::<1, 2>(({ let w0 = l64(v333); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))));
													v337 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
													sta_u32(v72, v299, v337);
													v339 = fla((cx.fp as u64).wrapping_add(6404), 8);
													v340 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
													sta_u32(v76, v299, v340);
													v342 = orr_r(v243, v299);
													(v303, v304) = (v342, v295);
													break 'b43;
												} else {
													(v303, v304) = (v243, v295);
													break 'b43;
												}
											} else {
												(v303, v304) = (v243, v242);
												break 'b43;
											}
										}
										'b53: {
											v305 = bic_r(v262, v303);
											v306 = any(&v305);
											if v306 {
												v344 = fla((cx.fp as u64).wrapping_add(8704), 80);
												cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v305, 80);
												v346 = fla((cx.fp as u64).wrapping_add(8768), 80);
												v347 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v348 = v347;
												v349 = and_r(v305, v348);
												v350 = bic_r(v305, v348);
												v351 = bsl_r(v349, splat(0u32 as u32), v244);
												v352 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
												v354 = lda_u32(add64(v352, splat64(36u64 as u64)), v350);
												v355 = bsl_r(v350, v354, v351);
												v356 = bsl_r(v305, v355, v245);
												(v368, v369, v370, v371, v372, v373) = (v305, splat(0u32 as u32), v246, v247, v248, v303);
												'l52: loop {
													v374 = any(&v368);
													if v374 {
														v377 = clt_r(v369, v356);
														v378 = and_r(v368, v377);
														v379 = any(&v378);
														if v379 {
															v382 = (words1(v369)[first(&v378) & 7] as u32);
															v383 = if20871e5a93d6e5a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v378, v50, v382);
															v385 = lda_u32(add64(v383, splat64(0u64 as u64)), v378);
															v387 = lda_u32(add64(v383, splat64(4u64 as u64)), v378);
															v389 = ceq_r(v241, splat(0u32 as u32));
															v390 = and_r(v378, v389);
															v391 = bic_r(v378, v389);
															v392 = ceq_r(v387, splat(2u32 as u32));
															v393 = v392;
															v394 = and_r(v390, v393);
															v395 = lda_u32(v87, v394);
															v399 = bsl_r(v390, and_r(and_r(v392, cge_r(v385, v395)), splat(1)), v370);
															v400 = ceq_r(v387, splat(0u32 as u32));
															v401 = v400;
															v402 = and_r(v391, v401);
															v403 = lda_u32(v87, v402);
															v407 = bsl_r(v391, and_r(and_r(v400, ceq_r(v385, v403)), splat(1)), v399);
															v408 = cne_r(v407, R([vdupq_n_u32(0); 1]));
															(v411, v412, v413, v414, v415) = (v378, splat(0u32 as u32), v408, v371, v372);
															'l65: loop {
																'b70: {
																	v416 = any(&v411);
																	if v416 {
																		v429 = lda_u32(v87, v411);
																		v432 = and_r(clt_r(v412, v429), v413);
																		v433 = and_r(v411, v432);
																		v434 = any(&v433);
																		if v434 {
																			v437 = add64(v383, splat64(8u64 as u64));
																			v441 = lda_u16(add64(v437, cat_w(mul_r(splat(2u32 as u32), v412), R([vdupq_n_u32(0); 1]))), v433);
																			v443 = bsl_r(v433, v441, v414);
																			v445 = lda_u64(add64(a0, splat64(280u64 as u64)), v433);
																			v451 = bsl_r(v433, and_r((lo::<1, 2>(shrv64(v445, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v412), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v415);
																			v453 = bsl_r(v433, ceq_r(v443, v451), v413);
																			v454 = bic_r(v433, v373);
																			v455 = any(&v454);
																			if v455 {
																				v459 = bsl_r(v454, add_r(v412, splat(1u32 as u32)), v412);
																				(v411, v412, v413, v414, v415) = (v454, v459, v453, v443, v451);
																				continue 'l65;
																			} else {
																				(v418, v419, v420) = (v453, v443, v451);
																				break 'b70;
																			}
																		} else {
																			(v418, v419, v420) = (v413, v414, v415);
																			break 'b70;
																		}
																	} else {
																		(v418, v419, v420) = (v413, v414, v415);
																		break 'b70;
																	}
																}
																'b77: {
																	v421 = bic_r(v378, v373);
																	v423 = ceq_r(v418, R([vdupq_n_u32(0); 1]));
																	v424 = and_r(v421, v423);
																	v425 = bic_r(v421, v424);
																	v426 = bic_r(v425, v373);
																	v427 = any(&v426);
																	if v427 {
																		'b78: {
																			v462 = and_r(v426, v389);
																			v463 = any(&v462);
																			if v463 {
																				sta_u32(v80, v462, splat(4u32 as u32));
																				id8ccfce5620c9d3a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v462, a0, v383);
																				v472 = orr_r(v373, v462);
																				v475 = v472;
																				break 'b78;
																			} else {
																				v475 = v373;
																				break 'b78;
																			}
																		}
																		v476 = bic_r(v426, v424);
																		v477 = bic_r(v476, v475);
																		v478 = any(&v477);
																		if v478 {
																			(v482, v483, v484) = (v477, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
																			'l83: loop {
																				'b88: {
																					v485 = any(&v482);
																					if v485 {
																						v503 = lda_u32(v87, v482);
																						v505 = clt_r(v483, v503);
																						v506 = and_r(v482, v505);
																						v507 = any(&v506);
																						if v507 {
																							v510 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																							v511 = (words1(v483)[first(&v506) & 7] as u32);
																							v512 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, a0, v511);
																							v514 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v506, v510, 0u32, v484, v512);
																							v515 = bsl_w(v506, v514, v484);
																							v516 = bic_r(v506, v475);
																							v517 = any(&v516);
																							if v517 {
																								v521 = bsl_r(v516, add_r(v483, splat(1u32 as u32)), v483);
																								(v482, v483, v484) = (v516, v521, v515);
																								continue 'l83;
																							} else {
																								v487 = v515;
																								break 'b88;
																							}
																						} else {
																							v487 = v484;
																							break 'b88;
																						}
																					} else {
																						v487 = v484;
																						break 'b88;
																					}
																				}
																				v488 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																				v489 = (words1(v369)[first(&v477) & 7] as u32);
																				v490 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v477, v488, 0u32, v489, v487);
																				sta_u32(v80, v477, splat(1u32 as u32));
																				sta_u32(add64(a0, splat64(320u64 as u64)), v477, v369);
																				sta_u32(v72, v477, (lo::<1, 2>(shr64(v490, (32u64 as u32) % 64))));
																				v497 = lda_u32(v72, v477);
																				sta_u32(v76, v477, add_r(v497, (lo::<1, 2>(v490))));
																				v501 = orr_r(v475, v477);
																				v466 = v501;
																				break 'b77;
																			}
																		} else {
																			v466 = v475;
																			break 'b77;
																		}
																	} else {
																		v466 = v373;
																		break 'b77;
																	}
																}
																v467 = bic_r(v378, v466);
																v468 = any(&v467);
																if v468 {
																	v525 = bsl_r(v467, add_r(v369, splat(1u32 as u32)), v369);
																	(v368, v369, v370, v371, v372, v373) = (v467, v525, v407, v419, v420, v466);
																	continue 'l52;
																} else {
																	(v359, v360, v361, v362, v363, v364) = (v466, v355, v356, v407, v419, v420);
																	break 'b53;
																}
															}
														} else {
															(v359, v360, v361, v362, v363, v364) = (v373, v355, v356, v370, v371, v372);
															break 'b53;
														}
													} else {
														(v359, v360, v361, v362, v363, v364) = (v373, v355, v356, v370, v371, v372);
														break 'b53;
													}
												}
											} else {
												(v359, v360, v361, v362, v363, v364) = (v303, v244, v245, v246, v247, v248);
												break 'b53;
											}
										}
										v365 = bic_r(v262, v359);
										v366 = any(&v365);
										if v366 {
											v529 = bsl_r(v365, add_r(v241, splat(1u32 as u32)), v241);
											(v240, v241, v242, v243, v244, v245, v246, v247, v248) = (v365, v529, v304, v359, v360, v361, v362, v363, v364);
											continue 'l28;
										} else {
											v251 = v359;
											break 'b36;
										}
									} else {
										v251 = v243;
										break 'b36;
									}
								} else {
									v251 = v243;
									break 'b36;
								}
							}
							v252 = bic_r(v188, v251);
							v253 = any(&v252);
							if v253 {
								v533 = ceq_r(v194, splat(0u32 as u32));
								v534 = and_r(v252, v533);
								v535 = orr_r(v251, v534);
								v536 = bic_r(v252, v535);
								v537 = any(&v536);
								if v537 {
									v540 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
									v541 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
									(v544, v545, v546) = (v536, v540, v541);
									'l50: loop {
										'b62: {
											v547 = any(&v544);
											if v547 {
												v555 = clt_r(v545, v546);
												v556 = and_r(v544, v555);
												v557 = any(&v556);
												if v557 {
													v561 = R(core::array::from_fn(|r| vshlq_u32(add_r(v545, v546).0[r], vdupq_n_s32(-1))));
													v562 = i7d3985f1708039d0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v556, a0, v50, v561, v194);
													v564 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v562.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
													v565 = and_r(v556, v564);
													v566 = bic_r(v556, v564);
													v568 = bsl_r(v565, add_r(v561, splat(1u32 as u32)), v545);
													v569 = bsl_r(v566, v561, v546);
													v570 = bic_r(v556, v535);
													(v544, v545, v546) = (v570, v568, v569);
													continue 'l50;
												} else {
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										sta_u32(v80, v536, splat(0u32 as u32));
										sta_u32(add64(a0, splat64(332u64 as u64)), v536, v194);
										sta_u32(v72, v536, v545);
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		if6e9274e1d0db6ab(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, v44, a1);
		return ;
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2d2d64943db6527(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v18)) as u32), a4), 1u32);
		v23 = lo::<1, 2>(v22);
		v25 = cne_r(v23, splat(255u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i4c1db085dbef8dd9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, a6, a7);
			v30 = bsl_r(v26, v29, v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	return v33;
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2e4feac1489acf6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v138: R<1>;
	'b5: {
		v5 = k;
		v17 = i4cb74bd4aa36ec75(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
		v20 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(44u32 as u32));
		v21 = and_r(v5, v20);
		v22 = bic_r(v5, v21);
		v23 = any(&v22);
		if v23 {
			v25 = fla((cx.fp as u64).wrapping_add(768), 24);
			v26 = fla((cx.fp as u64).wrapping_add(1536), 24);
			iba165c63d0c6093b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v22, a0, a1);
			v28 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v22, 24);
			cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v22, 24);
			v31 = fla((cx.fp as u64).wrapping_add(776), 24);
			v32 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			v33 = fla((cx.fp as u64).wrapping_add(780), 24);
			v34 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v35 = clt_r(v32, v34);
			v36 = v35;
			v37 = and_r(v22, v36);
			v38 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v39 = cat_w(v32, R([vdupq_n_u32(0); 1]));
			v41 = lda_u8(add64(v38, v39), v37);
			v44 = and_r(v35, ceq_r(v41, splat((45i64 as i32) as u32)));
			v45 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v46 = clt_r(v32, v45);
			v47 = v46;
			v48 = and_r(v22, v47);
			v49 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v51 = lda_u8(add64(v49, v39), v48);
			v53 = ceq_r(v51, splat((45i64 as i32) as u32));
			v54 = v53;
			v55 = bic_r(v48, v54);
			v56 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v58 = lda_u8(add64(v56, v39), v55);
			v63 = and_r(v46, orr_r(v53, ceq_r(v58, splat((43i64 as i32) as u32))));
			v64 = and_r(v22, v63);
			v66 = bsl_r(v64, add_r(v32, splat(1u32 as u32)), v32);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v69 = ceq_r(v66, v67);
			v70 = and_r(v22, v69);
			v71 = orr_r(v21, v70);
			v72 = bic_r(v22, v71);
			v73 = any(&v72);
			if v73 {
				v78 = v44;
				v79 = bic_r(v72, v78);
				v80 = bsl_w(v79, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v83, v84, v85, v86, v87) = (v72, v66, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v71);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v96 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
							v98 = clt_r(v84, v96);
							v99 = and_r(v83, v98);
							v100 = any(&v99);
							if v100 {
								v103 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
								v106 = lda_u8(add64(v103, cat_w(v84, R([vdupq_n_u32(0); 1]))), v99);
								v108 = sub_r(v106, splat(48u32 as u32));
								v109 = cgt_r(v108, splat(9u32 as u32));
								v110 = v109;
								v111 = bic_r(v99, v110);
								v112 = cat_w(v108, R([vdupq_n_u32(0); 1]));
								v113 = sub64(v80, v112);
								v117 = orr_r(v109, lt64(({ let w0 = l64(v113); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v85));
								v118 = and_r(v99, v117);
								v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v86);
								v120 = orr_r(v87, v118);
								v121 = bic_r(v99, v120);
								v124 = bsl_w(v121, add64(mul64(v85, splat64(10u64 as u64)), v112), v85);
								v125 = any(&v121);
								if v125 {
									v129 = bsl_r(v121, add_r(v84, splat(1u32 as u32)), v84);
									(v83, v84, v85, v86, v87) = (v121, v129, v124, v119, v120);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v120, v124, v119);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v87, v85, v86);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v87, v85, v86);
							break 'b11;
						}
					}
					v93 = bic_r(v72, v90);
					v94 = any(&v93);
					if v94 {
						v132 = bic_r(v93, v78);
						v134 = sub64(splat64(0u64 as u64), v91);
						(((a2 as u64)) as *mut i64).write_unaligned((l64(bsl_w(v132, v91, v134))[last(&v93)] as i64));
						v138 = bsl_r(v93, splat(if true { u32::MAX } else { 0 }), v92);
						v76 = v138;
						break 'b5;
					} else {
						v76 = v92;
						break 'b5;
					}
				}
			} else {
				v76 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v76 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v76;
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2e5c7ebb4a49cd3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: bool, a4: R<1>, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: i64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v53: i64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b3: {
		v1 = k;
		v10 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		if a3 {
			v15 = v10;
			break 'b3;
		} else {
			v15 = v11;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v19 = v11;
			break 'b6;
		} else {
			v19 = v10;
			break 'b6;
		}
	}
	'b9: {
		v20 = i1507d44a448b60f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v15, a4);
		v21 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v22 = v21;
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i1507d44a448b60f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v23, a0, v19, a4);
			v27 = bsl_r(v23, v26, v21);
			v30 = v27;
			break 'b9;
		} else {
			v30 = v21;
			break 'b9;
		}
	}
	'b14: {
		v31 = v30;
		v32 = and_r(v1, v31);
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			'b15: {
				v36 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v33, a0, v15, a4);
				v37 = fla((cx.fp as u64).wrapping_add(14592), 80);
				i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v33, a0, v36);
				v39 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v33, 80);
				v41 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v33, v37, a4, splat(a2 as u32));
				(((a5 as u64)) as *mut i64).write_unaligned((l64(v41)[last(&v33)] as i64));
				v43 = (((a5 as u64)) as *const i64).read_unaligned();
				v44 = i5880ba87f276cb8d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v33, a0, v19, a2, v43);
				v45 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
				v46 = v45;
				v47 = and_r(v33, v46);
				v48 = any(&v47);
				if v48 {
					v53 = (((a5 as u64)) as *const i64).read_unaligned();
					v54 = fla((cx.fp as u64).wrapping_add(14592), 352);
					v55 = fla((cx.fp as u64).wrapping_add(25856), 352);
					i033f944387d2f914(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v47, a0, v15, a2, v53);
					v57 = (cx.fp as u64).wrapping_add(67072);
					cpy(at((cx.fp as u64).wrapping_add(25856), iota(0), 352), [(v57 as u64); 8], &v47, 352);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(25856), &v47, 352);
					v60 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v47, v54);
					v62 = bsl_r(v47, ceq_r(v60, a4), v45);
					v65 = v62;
					break 'b15;
				} else {
					v65 = v45;
					break 'b15;
				}
			}
			v66 = bsl_r(v33, v65, splat(if false { u32::MAX } else { 0 }));
			v51 = v66;
			break 'b14;
		} else {
			v51 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v51;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if32b77a7caca12f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v196: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v214: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v237: u64;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v230: R<1>;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: bool;
	let mut v258: u32;
	let mut v259: bool;
	let mut v262: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v269: R<1>;
	let mut v279: bool;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v293: R<1>;
	let mut v295: u32;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v836: u32;
	let mut v837: R<1>;
	let mut v838: R<2>;
	let mut v840: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v349: bool;
	let mut v847: bool;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v338: R<1>;
	let mut v357: u32;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v351: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v849: R<1>;
	let mut v1002: bool;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v1004: R<1>;
	let mut v385: u32;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v875: R<1>;
	let mut v898: u32;
	let mut v899: u64;
	let mut v900: u32;
	let mut v901: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<2>;
	let mut v910: R<1>;
	let mut v911: R<2>;
	let mut v1012: u32;
	let mut v1013: u32;
	let mut v1014: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v426: bool;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: bool;
	let mut v917: bool;
	let mut v1022: R<1>;
	let mut v1018: R<1>;
	let mut v1020: R<1>;
	let mut v403: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v880: u32;
	let mut v881: u32;
	let mut v883: R<1>;
	let mut v886: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v987: u32;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: bool;
	let mut v1059: u32;
	let mut v1060: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<2>;
	let mut v1065: R<2>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v434: u32;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v887: R<1>;
	let mut v888: bool;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: bool;
	let mut v1030: u32;
	let mut v1031: R<1>;
	let mut v1036: R<1>;
	let mut v1038: R<2>;
	let mut v1042: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v419: R<1>;
	let mut v456: bool;
	let mut v891: R<1>;
	let mut v932: R<1>;
	let mut v934: R<1>;
	let mut v937: R<1>;
	let mut v1048: R<1>;
	let mut v1049: bool;
	let mut v1072: bool;
	let mut v1201: u64;
	let mut v1202: u64;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v940: bool;
	let mut v1052: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: bool;
	let mut v1074: R<1>;
	let mut v469: u32;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v477: u32;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v460: bool;
	let mut v942: u32;
	let mut v943: u32;
	let mut v945: R<1>;
	let mut v948: R<1>;
	let mut v1088: u32;
	let mut v1089: u32;
	let mut v1090: bool;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: bool;
	let mut v496: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: bool;
	let mut v1093: R<1>;
	let mut v1095: R<1>;
	let mut v1098: R<1>;
	let mut v1114: u32;
	let mut v1115: u64;
	let mut v1116: u32;
	let mut v1117: R<1>;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<2>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1129: R<2>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v590: R<1>;
	let mut v591: u64;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v958: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: bool;
	let mut v968: R<1>;
	let mut v969: R<2>;
	let mut v1099: R<1>;
	let mut v1100: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: bool;
	let mut v1137: bool;
	let mut v511: u32;
	let mut v512: u32;
	let mut v513: u32;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v973: u32;
	let mut v974: u32;
	let mut v976: R<1>;
	let mut v977: u32;
	let mut v980: R<2>;
	let mut v970: R<1>;
	let mut v971: bool;
	let mut v1107: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1142: bool;
	let mut v1193: u32;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v518: bool;
	let mut v580: R<1>;
	let mut v602: u64;
	let mut v603: bool;
	let mut v984: R<1>;
	let mut v1145: u32;
	let mut v1146: u32;
	let mut v1147: bool;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v607: R<1>;
	let mut v1154: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v576: R<1>;
	let mut v536: u32;
	let mut v537: u64;
	let mut v539: u32;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: u32;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v610: u32;
	let mut v611: u64;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1159: bool;
	let mut v553: bool;
	let mut v616: bool;
	let mut v1162: u32;
	let mut v1163: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<2>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1177: R<1>;
	let mut v1179: R<2>;
	let mut v1182: R<1>;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<2>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: bool;
	let mut v1186: R<1>;
	let mut v1187: bool;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v561: R<1>;
	let mut v631: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v1190: R<1>;
	let mut v640: R<1>;
	let mut v652: bool;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v662: u32;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v670: u32;
	let mut v672: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v706: u32;
	let mut v707: u32;
	let mut v708: u32;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v713: bool;
	let mut v827: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v823: R<1>;
	let mut v726: u32;
	let mut v727: u32;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v731: R<1>;
	let mut v736: u32;
	let mut v737: u64;
	let mut v739: u32;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v746: u32;
	let mut v748: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v760: R<1>;
	let mut v762: R<2>;
	let mut v765: R<1>;
	let mut v769: R<1>;
	let mut v773: R<1>;
	let mut v775: R<2>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v810: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v819: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
				core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
				(v191, v192, v193) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v194 = any(&v191);
						if v194 {
							v207 = clt_r(v192, splat(v176 as u32));
							v208 = and_r(v191, v207);
							v209 = any(&v208);
							if v209 {
								'b23: {
									v212 = (words1(v192)[first(&v208) & 7] as u32);
									v213 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									v214 = (v213 != 4294967295u32);
									if v214 {
										v217 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
										v218 = bsl_r(v208, v217, splat(if v214 { u32::MAX } else { 0 }));
										v221 = v218;
										break 'b23;
									} else {
										v221 = splat(if v214 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v222 = v221;
								v223 = and_r(v208, v222);
								v225 = bsl_r(v223, add_r(v193, splat(1u32 as u32)), v193);
								v226 = bic_r(v208, v149);
								v227 = any(&v226);
								if v227 {
									v230 = bsl_r(v226, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v226, v230, v225);
									continue 'l13;
								} else {
									v196 = v225;
									break 'b18;
								}
							} else {
								v196 = v193;
								break 'b18;
							}
						} else {
							v196 = v193;
							break 'b18;
						}
					}
					'b24: {
						v197 = (((v178 as u64)) as *const u32).read_unaligned();
						v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v237 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 7] as u64);
							v238 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v237);
							v240 = bsl_r(v203, splat(if ((!v238)) { u32::MAX } else { 0 }), v201);
							v243 = v240;
							break 'b24;
						} else {
							v243 = v201;
							break 'b24;
						}
					}
					v244 = v243;
					v245 = and_r(v150, v244);
					v246 = orr_r(v149, v245);
					v247 = bic_r(v150, v246);
					v248 = any(&v247);
					if v248 {
						'b31: {
							v250 = (((v178 as u64)) as *const u32).read_unaligned();
							v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v247, v87, v250);
							v253 = (((v251.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v254 = (v253 != 0u32);
							if v254 {
								v258 = (((v251.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v259 = (v258 == 0u32);
								v262 = v259;
								break 'b31;
							} else {
								v262 = v254;
								break 'b31;
							}
						}
						'b35: {
							v263 = splat(if v262 { u32::MAX } else { 0 });
							v264 = and_r(v247, v263);
							v265 = any(&v264);
							if v265 {
								(v273, v274, v275, v276, v277, v278) = (v264, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v279 = any(&v273);
										if v279 {
											v287 = clt_r(v274, splat(8u32 as u32));
											v288 = and_r(v273, v287);
											v289 = any(&v288);
											if v289 {
												'b51: {
													v293 = add_r(splat(v174.wrapping_mul(8u32) as u32), v274);
													v295 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v298 = add_r(add_r(splat(v295 as u32), mul_r(splat(128u32 as u32), v293)), splat(8u32 as u32));
													v301 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v288, v298), 1);
													v303 = bsl_r(v288, cne_r(v301, splat(0u32 as u32)), v275);
													v305 = ceq_r(v303, R([vdupq_n_u32(0); 1]));
													v306 = and_r(v288, v305);
													v307 = bic_r(v288, v306);
													v308 = bic_r(v307, v246);
													v309 = any(&v308);
													if v309 {
														v312 = bsl_r(v308, splat(if true { u32::MAX } else { 0 }), v276);
														v313 = add_r(splat(5u32 as u32), v274);
														v317 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v308, v313), 4);
														v318 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v308, v87, v317);
														v320 = lda_u32(add64(v318, splat64(328u64 as u64)), v308);
														v322 = bsl_r(v308, ceq_r(v320, splat(810440018u32 as u32)), v277);
														v323 = v322;
														v324 = and_r(v308, v323);
														v326 = lda_u32(add64(v318, splat64(332u64 as u64)), v324);
														v328 = bsl_r(v324, add_r(v278, v326), v278);
														(v331, v332, v333) = (v312, v322, v328);
														break 'b51;
													} else {
														(v331, v332, v333) = (v276, v277, v278);
														break 'b51;
													}
												}
												v334 = bic_r(v288, v246);
												v335 = any(&v334);
												if v335 {
													v338 = bsl_r(v334, add_r(v274, splat(1u32 as u32)), v274);
													(v273, v274, v275, v276, v277, v278) = (v334, v338, v303, v331, v332, v333);
													continue 'l34;
												} else {
													(v281, v282) = (v333, v331);
													break 'b42;
												}
											} else {
												(v281, v282) = (v278, v276);
												break 'b42;
											}
										} else {
											(v281, v282) = (v278, v276);
											break 'b42;
										}
									}
									v283 = bic_r(v264, v246);
									v284 = any(&v283);
									if v284 {
										(v343, v344, v345, v346, v347, v348) = (v283, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v281);
										'l52: loop {
											'b65: {
												v349 = any(&v343);
												if v349 {
													v357 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v358 = bsl_r(v343, splat(v357 as u32), v345);
													v360 = clt_r(v344, v358);
													v361 = and_r(v343, v360);
													v362 = any(&v361);
													if v362 {
														'b82: {
															v365 = mul_r(splat(8u32 as u32), v344);
															v368 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v365, splat(4u32 as u32))));
															v371 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v361, v368), 1);
															v372 = bsl_r(v361, v371, v346);
															v373 = cne_r(v372, splat(4294967295u32 as u32));
															v374 = v373;
															v375 = and_r(v361, v374);
															v378 = and_r(v373, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v372.0[r], vdupq_n_s32(-3)))), splat(v174 as u32)));
															v379 = v378;
															v380 = and_r(v361, v379);
															v381 = any(&v380);
															if v381 {
																v385 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v388 = add_r(add_r(splat(v385 as u32), mul_r(splat(128u32 as u32), v372)), splat(8u32 as u32));
																v391 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v380, v388), 1);
																v393 = bsl_r(v380, cne_r(v391, splat(0u32 as u32)), v378);
																v396 = v393;
																break 'b82;
															} else {
																v396 = v378;
																break 'b82;
															}
														}
														'b104: {
															v397 = v396;
															v398 = and_r(v361, v397);
															v399 = any(&v398);
															if v399 {
																v403 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v365, splat(2u32 as u32))));
																v406 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v398, v403), 1);
																v407 = bsl_r(v398, v406, v347);
																v408 = i96c8f84c1060e180(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v398, v87, v407);
																v410 = bsl_r(v398, add_r(v348, v408), v348);
																(v413, v414) = (v407, v410);
																break 'b104;
															} else {
																(v413, v414) = (v347, v348);
																break 'b104;
															}
														}
														v415 = bic_r(v361, v246);
														v416 = any(&v415);
														if v416 {
															v419 = bsl_r(v415, add_r(v344, splat(1u32 as u32)), v344);
															(v343, v344, v345, v346, v347, v348) = (v415, v419, v358, v372, v413, v414);
															continue 'l52;
														} else {
															v351 = v414;
															break 'b65;
														}
													} else {
														v351 = v348;
														break 'b65;
													}
												} else {
													v351 = v348;
													break 'b65;
												}
											}
											v352 = v282;
											v353 = and_r(v283, v352);
											v354 = any(&v353);
											if v354 {
												(v424, v425) = (v353, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v426 = any(&v424);
														if v426 {
															v438 = clt_r(v425, mul_r(splat(2u32 as u32), v351));
															v439 = and_r(v424, v438);
															v440 = any(&v439);
															if v440 {
																v444 = bsl_r(v439, mul_r(v425, splat(2u32 as u32)), v425);
																v445 = bic_r(v439, v246);
																(v424, v425) = (v445, v444);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v428 = bic_r(v353, v246);
													v430 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v425));
													v432 = add_r(add_r(v430, splat(4u32 as u32)), splat(160u32 as u32));
													v434 = (((base_on(&v428, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													(v448, v449, v450, v451, v452, v453, v454, v455) = (v428, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v432);
													'l119: loop {
														'b139: {
															v456 = any(&v448);
															if v456 {
																v463 = clt_r(v449, splat(v434 as u32));
																v464 = and_r(v448, v463);
																v465 = any(&v464);
																if v465 {
																	v469 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																	v471 = add_r(splat(v469 as u32), mul_r(splat(4u32 as u32), v449));
																	v474 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v464, v471), 1);
																	v475 = bsl_r(v464, v474, v450);
																	v477 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v479 = add_r(splat(v477 as u32), mul_r(splat(4u32 as u32), v475));
																	v482 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v464, v479), 1);
																	v483 = bsl_r(v464, v482, v451);
																	v484 = add_r(v483, splat(24u32 as u32));
																	v487 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v464, v484), 1);
																	(v490, v491, v492, v493, v494, v495) = (v464, splat(1u32 as u32), v452, v453, v454, v455);
																	'l145: loop {
																		'b164: {
																			v496 = any(&v490);
																			if v496 {
																				v506 = clt_r(v491, v487);
																				v507 = and_r(v490, v506);
																				v508 = any(&v507);
																				if v508 {
																					'b187: {
																						v511 = (words1(v449)[first(&v507) & 7] as u32);
																						v512 = (words1(v491)[first(&v507) & 7] as u32);
																						v513 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v156, v165, v174, v511, v512);
																						if ((v513 == 0u32)) {
																							(v523, v524, v525, v526) = (v492, v493, v494, v495);
																							break 'b187;
																						} else {
																							v518 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v156, v165, v174, v511, v512, v513);
																							if ((!v518)) {
																								(v523, v524, v525, v526) = (v492, v493, v494, v495);
																								break 'b187;
																							} else {
																								if v508 {
																									v536 = (((v101.wrapping_add((((5u32.wrapping_add(((v513.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v537 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v507, v87, v536);
																									v539 = (((v537.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v541 = bsl_r(v507, splat(if ((v539 == 810440018u32)) { u32::MAX } else { 0 }), v492);
																									v542 = v541;
																									v543 = and_r(v507, v542);
																									v544 = bic_r(v507, v542);
																									v546 = (((base_on(&v543, (v537.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																									v548 = bsl_r(v544, splat(0u32 as u32), bsl_r(v543, splat(v546 as u32), v493));
																									(v551, v552) = (v507, splat(16u32 as u32));
																									'l203: loop {
																										'b214: {
																											v553 = any(&v551);
																											if v553 {
																												v565 = clt_r(v552, mul_r(splat(2u32 as u32), v548));
																												v566 = and_r(v551, v565);
																												v567 = any(&v566);
																												if v567 {
																													v571 = bsl_r(v566, mul_r(v552, splat(2u32 as u32)), v552);
																													v572 = bic_r(v566, v246);
																													(v551, v552) = (v572, v571);
																													continue 'l203;
																												} else {
																													break 'b214;
																												}
																											} else {
																												break 'b214;
																											}
																										}
																										v555 = bic_r(v507, v246);
																										v557 = bsl_r(v555, add_r(v494, splat(1u32 as u32)), v494);
																										v561 = bsl_r(v555, add_r(v495, mul_r(splat(4u32 as u32), add_r(v552, v548))), v495);
																										(v523, v524, v525, v526) = (v541, v548, v557, v561);
																										break 'b187;
																									}
																								} else {
																									(v523, v524, v525, v526) = (v492, v493, v494, v495);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v527 = bic_r(v507, v246);
																					v528 = any(&v527);
																					if v528 {
																						v576 = bsl_r(v527, add_r(v491, splat(1u32 as u32)), v491);
																						(v490, v491, v492, v493, v494, v495) = (v527, v576, v523, v524, v525, v526);
																						continue 'l145;
																					} else {
																						(v498, v499, v500, v501) = (v523, v524, v525, v526);
																						break 'b164;
																					}
																				} else {
																					(v498, v499, v500, v501) = (v492, v493, v494, v495);
																					break 'b164;
																				}
																			} else {
																				(v498, v499, v500, v501) = (v492, v493, v494, v495);
																				break 'b164;
																			}
																		}
																		v502 = bic_r(v464, v246);
																		v503 = any(&v502);
																		if v503 {
																			v580 = bsl_r(v502, add_r(v449, splat(1u32 as u32)), v449);
																			(v448, v449, v450, v451, v452, v453, v454, v455) = (v502, v580, v475, v483, v498, v499, v500, v501);
																			continue 'l119;
																		} else {
																			(v458, v459) = (v500, v501);
																			break 'b139;
																		}
																	}
																} else {
																	(v458, v459) = (v454, v455);
																	break 'b139;
																}
															} else {
																(v458, v459) = (v454, v455);
																break 'b139;
															}
														}
														v460 = any(&v428);
														if v460 {
															'b165: {
																v584 = cgt_r(v458, splat(8u32 as u32));
																v585 = and_r(v428, v584);
																v586 = any(&v585);
																if v586 {
																	{ let a = [(v251.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v585); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v591 = v112.wrapping_add(360u64);
																	(((v591 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v594 = orr_r(v246, v585);
																	v597 = v594;
																	break 'b165;
																} else {
																	v597 = v246;
																	break 'b165;
																}
															}
															v598 = bic_r(v428, v597);
															v599 = any(&v598);
															if v599 {
																v602 = (l64(cat_w(v459, R([vdupq_n_u32(0); 1])))[first(&v598) & 7] as u64);
																v603 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v598, v112, 15u32, v602);
																if ((!v603)) {
																	v607 = orr_r(v597, v598);
																	v269 = v607;
																	break 'b35;
																} else {
																	if v599 {
																		v610 = (((v181 as u64)) as *const u32).read_unaligned();
																		v611 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v598, v87, v610);
																		(v614, v615) = (v598, splat(0u32 as u32));
																		'l204: loop {
																			'b217: {
																				v616 = any(&v614);
																				if v616 {
																					v625 = clt_r(v615, v425);
																					v626 = and_r(v614, v625);
																					v627 = any(&v626);
																					if v627 {
																						v631 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v615));
																						{ let i = words1(v631); stj_u32(v626, splat(0u32 as u32), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v635 = bic_r(v626, v597);
																						v636 = any(&v635);
																						if v636 {
																							v640 = bsl_r(v635, add_r(v615, splat(1u32 as u32)), v615);
																							(v614, v615) = (v635, v640);
																							continue 'l204;
																						} else {
																							break 'b217;
																						}
																					} else {
																						break 'b217;
																					}
																				} else {
																					break 'b217;
																				}
																			}
																			(((v611.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v425)[last(&v598)] as u32));
																			{ let i = words1(v430); stj_u32(v598, v458, |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v643, v644, v645, v646, v647, v648, v649, v650, v651) = (v598, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v432);
																			'l222: loop {
																				'b227: {
																					v652 = any(&v643);
																					if v652 {
																						v656 = clt_r(v644, splat(v434 as u32));
																						v657 = and_r(v643, v656);
																						v658 = any(&v657);
																						if v658 {
																							v662 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																							v664 = add_r(splat(v662 as u32), mul_r(splat(4u32 as u32), v644));
																							v667 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v657, v664), 1);
																							v668 = bsl_r(v657, v667, v645);
																							v670 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v672 = add_r(splat(v670 as u32), mul_r(splat(4u32 as u32), v668));
																							v675 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v657, v672), 1);
																							v676 = bsl_r(v657, v675, v646);
																							v677 = add_r(v676, splat(24u32 as u32));
																							v680 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v657, v677), 1);
																							(v683, v684, v685, v686, v687, v688, v689) = (v657, splat(1u32 as u32), v647, v648, v649, v650, v651);
																							'l228: loop {
																								'b235: {
																									v690 = any(&v683);
																									if v690 {
																										v701 = clt_r(v684, v680);
																										v702 = and_r(v683, v701);
																										v703 = any(&v702);
																										if v703 {
																											'b240: {
																												v706 = (words1(v644)[first(&v702) & 7] as u32);
																												v707 = (words1(v684)[first(&v702) & 7] as u32);
																												v708 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v702, v156, v165, v174, v706, v707);
																												if ((v708 == 0u32)) {
																													(v718, v719, v720, v721, v722) = (v685, v686, v687, v688, v689);
																													break 'b240;
																												} else {
																													v713 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v702, v156, v165, v174, v706, v707, v708);
																													if ((!v713)) {
																														(v718, v719, v720, v721, v722) = (v685, v686, v687, v688, v689);
																														break 'b240;
																													} else {
																														if v703 {
																															v726 = v708.wrapping_sub(1u32);
																															v727 = (v726 & 255u32);
																															v728 = bsl_r(v702, v430, v685);
																															v729 = add_r(v728, splat(4u32 as u32));
																															v731 = add_r(v729, mul_r(splat(20u32 as u32), v686));
																															v736 = (((v101.wrapping_add((((5u32.wrapping_add(v727) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v737 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v702, v87, v736);
																															v739 = (((v737.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															v741 = bsl_r(v702, splat(if ((v739 == 810440018u32)) { u32::MAX } else { 0 }), v687);
																															v742 = v741;
																															v743 = and_r(v702, v742);
																															v744 = bic_r(v702, v742);
																															v746 = (((base_on(&v743, (v737.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																															v748 = bsl_r(v744, splat(0u32 as u32), bsl_r(v743, splat(v746 as u32), v688));
																															(v751, v752) = (v702, splat(16u32 as u32));
																															'l247: loop {
																																'b252: {
																																	v753 = any(&v751);
																																	if v753 {
																																		v782 = clt_r(v752, mul_r(splat(2u32 as u32), v748));
																																		v783 = and_r(v751, v782);
																																		v784 = any(&v783);
																																		if v784 {
																																			v788 = bsl_r(v783, mul_r(v752, splat(2u32 as u32)), v752);
																																			v789 = bic_r(v783, v597);
																																			(v751, v752) = (v789, v788);
																																			continue 'l247;
																																		} else {
																																			break 'b252;
																																		}
																																	} else {
																																		break 'b252;
																																	}
																																}
																																v755 = bic_r(v702, v597);
																																v756 = add_r(v731, splat(0u32 as u32));
																																{ let i = words1(v756); stj_u32(v755, splat(v727 as u32), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v760 = add_r(v731, splat(4u32 as u32));
																																v762 = add64(splat64(v611 as u64), cat_w(v760, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v760); stj_u32(v755, splat(v726.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v765 = add_r(v731, splat(8u32 as u32));
																																{ let i = words1(v765); stj_u32(v755, v752, |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v769 = add_r(v731, splat(12u32 as u32));
																																{ let i = words1(v769); stj_u32(v755, v689, |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v773 = add_r(v731, splat(16u32 as u32));
																																v775 = add64(splat64(v611 as u64), cat_w(v773, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v773); stj_u32(v755, add_r(v689, mul_r(splat(4u32 as u32), v752)), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v792, v793) = (v755, splat(0u32 as u32));
																																'l253: loop {
																																	'b258: {
																																		v794 = any(&v792);
																																		if v794 {
																																			v804 = clt_r(v793, v752);
																																			v805 = and_r(v792, v804);
																																			v806 = any(&v805);
																																			if v806 {
																																				v810 = add_r(v689, mul_r(splat(4u32 as u32), v793));
																																				{ let i = words1(v810); stj_u32(v805, splat(0u32 as u32), |j| ((0u64.wrapping_add((v611 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v814 = bic_r(v805, v597);
																																				v815 = any(&v814);
																																				if v815 {
																																					v819 = bsl_r(v814, add_r(v793, splat(1u32 as u32)), v793);
																																					(v792, v793) = (v814, v819);
																																					continue 'l253;
																																				} else {
																																					break 'b258;
																																				}
																																			} else {
																																				break 'b258;
																																			}
																																		} else {
																																			break 'b258;
																																		}
																																	}
																																	v799 = bsl_r(v755, add_r(v689, mul_r(splat(4u32 as u32), add_r(v752, v748))), v689);
																																	v801 = bsl_r(v755, add_r(v686, splat(1u32 as u32)), v686);
																																	(v718, v719, v720, v721, v722) = (v728, v801, v741, v748, v799);
																																	break 'b240;
																																}
																															}
																														} else {
																															(v718, v719, v720, v721, v722) = (v685, v686, v687, v688, v689);
																															break 'b240;
																														}
																													}
																												}
																											}
																											v723 = bic_r(v702, v597);
																											v724 = any(&v723);
																											if v724 {
																												v823 = bsl_r(v723, add_r(v684, splat(1u32 as u32)), v684);
																												(v683, v684, v685, v686, v687, v688, v689) = (v723, v823, v718, v719, v720, v721, v722);
																												continue 'l228;
																											} else {
																												(v692, v693, v694, v695, v696) = (v718, v719, v720, v721, v722);
																												break 'b235;
																											}
																										} else {
																											(v692, v693, v694, v695, v696) = (v685, v686, v687, v688, v689);
																											break 'b235;
																										}
																									} else {
																										(v692, v693, v694, v695, v696) = (v685, v686, v687, v688, v689);
																										break 'b235;
																									}
																								}
																								v697 = bic_r(v657, v597);
																								v698 = any(&v697);
																								if v698 {
																									v827 = bsl_r(v697, add_r(v644, splat(1u32 as u32)), v644);
																									(v643, v644, v645, v646, v647, v648, v649, v650, v651) = (v697, v827, v668, v676, v692, v693, v694, v695, v696);
																									continue 'l222;
																								} else {
																									break 'b227;
																								}
																							}
																						} else {
																							break 'b227;
																						}
																					} else {
																						break 'b227;
																					}
																				}
																				if v599 {
																					(((v251.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v425)[last(&v598)] as u32));
																					v269 = v597;
																					break 'b35;
																				} else {
																					v269 = v597;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v269 = v597;
																		break 'b35;
																	}
																}
															} else {
																v269 = v597;
																break 'b35;
															}
														} else {
															v269 = v246;
															break 'b35;
														}
													}
												}
											} else {
												v269 = v246;
												break 'b35;
											}
										}
									} else {
										v269 = v246;
										break 'b35;
									}
								}
							} else {
								v269 = v246;
								break 'b35;
							}
						}
						v270 = bic_r(v247, v269);
						v271 = any(&v270);
						if v271 {
							'b50: {
								if v271 {
									(v836, v837, v838) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
									'l49: loop {
										(v844, v845, v846) = (v270, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v847 = any(&v844);
												if v847 {
													v858 = clt_r(v845, splat(v176 as u32));
													v859 = and_r(v844, v858);
													v860 = any(&v859);
													if v860 {
														'b84: {
															v863 = i1425cdc643892786(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v859, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v845, v172, v174);
															v864 = cne_r(v863, splat(4294967295u32 as u32));
															v865 = v864;
															v866 = and_r(v859, v865);
															v867 = any(&v866);
															if v867 {
																v870 = ia3a70977e510fab5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v866, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v845, v172);
																v872 = bsl_r(v866, ceq_r(v870, splat(v836 as u32)), v864);
																v875 = v872;
																break 'b84;
															} else {
																v875 = v864;
																break 'b84;
															}
														}
														'b108: {
															v876 = v875;
															v877 = and_r(v859, v876);
															v878 = any(&v877);
															if v878 {
																v880 = (words1(v863)[first(&v877) & 7] as u32);
																v881 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v877, v171, v880);
																v883 = bsl_r(v877, add_r(v846, splat(v881 as u32)), v846);
																v886 = v883;
																break 'b108;
															} else {
																v886 = v846;
																break 'b108;
															}
														}
														v887 = bic_r(v859, v269);
														v888 = any(&v887);
														if v888 {
															v891 = bsl_r(v887, add_r(v845, splat(1u32 as u32)), v845);
															(v844, v845, v846) = (v887, v891, v886);
															continue 'l53;
														} else {
															v849 = v886;
															break 'b68;
														}
													} else {
														v849 = v846;
														break 'b68;
													}
												} else {
													v849 = v846;
													break 'b68;
												}
											}
											'b86: {
												v851 = ceq_r(v849, splat(0u32 as u32));
												v852 = and_r(v270, v851);
												v853 = bic_r(v270, v852);
												v854 = bic_r(v853, v269);
												v855 = any(&v854);
												if v855 {
													v898 = (((v101.wrapping_add((((5u32.wrapping_add(v836) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v899 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v854, v87, v898);
													v900 = (words1(v849)[first(&v854) & 7] as u32);
													v901 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v854, v899, v900);
													v903 = ceq_r(v901, splat(4294967295u32 as u32));
													v904 = and_r(v854, v903);
													v905 = bic_r(v854, v903);
													v907 = bsl_r(v905, v901, bsl_r(v904, splat(268435455u32 as u32), v837));
													(v913, v914, v915, v916) = (v854, splat(0u32 as u32), v907, v838);
													'l85: loop {
														v917 = any(&v913);
														if v917 {
															v920 = clt_r(v914, splat(v176 as u32));
															v921 = and_r(v913, v920);
															v922 = any(&v921);
															if v922 {
																'b132: {
																	v925 = i1425cdc643892786(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v921, splat64(v87 as u64), splat64(v156 as u64), splat64(v159 as u64), splat64(v162 as u64), splat64(v165 as u64), splat64(v177 as u64), splat64(v168 as u64), splat64(v171 as u64), v914, v172, v174);
																	v926 = ceq_r(v925, splat(4294967295u32 as u32));
																	v927 = v926;
																	v928 = bic_r(v921, v927);
																	v929 = any(&v928);
																	if v929 {
																		v932 = ia3a70977e510fab5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v928, splat64(v156 as u64), splat64(v165 as u64), splat64(v168 as u64), v914, v172);
																		v934 = bsl_r(v928, cne_r(v932, splat(v836 as u32)), v926);
																		v937 = v934;
																		break 'b132;
																	} else {
																		v937 = v926;
																		break 'b132;
																	}
																}
																'b148: {
																	v938 = v937;
																	v939 = bic_r(v921, v938);
																	v940 = any(&v939);
																	if v940 {
																		v942 = (words1(v925)[first(&v939) & 7] as u32);
																		v943 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v939, v171, v942);
																		v945 = bsl_r(v939, splat(if ((v943 == 0u32)) { u32::MAX } else { 0 }), v937);
																		v948 = v945;
																		break 'b148;
																	} else {
																		v948 = v937;
																		break 'b148;
																	}
																}
																'b168: {
																	v949 = v948;
																	v950 = and_r(v921, v949);
																	v951 = bic_r(v921, v950);
																	v952 = bic_r(v951, v269);
																	v953 = any(&v952);
																	if v953 {
																		v958 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v925), splat(3u32 as u32))));
																		{ let i = words1(v958); stj_u32(v952, v915, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v963 = cne_r(v915, splat(268435455u32 as u32));
																		v964 = and_r(v952, v963);
																		v965 = any(&v964);
																		if v965 {
																			v973 = (words1(v925)[first(&v964) & 7] as u32);
																			v974 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, v171, v973);
																			v976 = bsl_r(v964, add_r(v915, splat(v974 as u32)), v915);
																			v977 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v964, v171, v973);
																			v980 = bsl_w(v964, add64(v916, splat64(((v977 as u64)) as u64)), v916);
																			(v968, v969) = (v976, v980);
																			break 'b168;
																		} else {
																			(v968, v969) = (v915, v916);
																			break 'b168;
																		}
																	} else {
																		(v968, v969) = (v915, v916);
																		break 'b168;
																	}
																}
																v970 = bic_r(v921, v269);
																v971 = any(&v970);
																if v971 {
																	v984 = bsl_r(v970, add_r(v914, splat(1u32 as u32)), v914);
																	(v913, v914, v915, v916) = (v970, v984, v968, v969);
																	continue 'l85;
																} else {
																	(v910, v911) = (v907, v969);
																	break 'b86;
																}
															} else {
																(v910, v911) = (v907, v916);
																break 'b86;
															}
														} else {
															(v910, v911) = (v907, v916);
															break 'b86;
														}
													}
												} else {
													(v910, v911) = (v837, v838);
													break 'b86;
												}
											}
											if v271 {
												v987 = v836.wrapping_add(1u32);
												if v271 {
													if ((v987 < 8u32)) {
														(v836, v837, v838) = (v987, v910, v911);
														continue 'l49;
													} else {
														v840 = v911;
														break 'b50;
													}
												} else {
													v840 = v911;
													break 'b50;
												}
											} else {
												v840 = v911;
												break 'b50;
											}
										}
									}
								} else {
									v840 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v271 {
								(v997, v998, v999, v1000, v1001) = (v270, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l62: loop {
									'b81: {
										v1002 = any(&v997);
										if v1002 {
											v1007 = clt_r(v998, splat(v176 as u32));
											v1008 = and_r(v997, v1007);
											v1009 = any(&v1008);
											if v1009 {
												'b101: {
													v1012 = (words1(v998)[first(&v1008) & 7] as u32);
													v1013 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1008, v156, v165, v168, v1012, v172, v174);
													v1014 = (v1013 == 4294967295u32);
													if v1014 {
														v1022 = splat(if v1014 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v1018 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1008, v156, v165, v168, v1012, v172);
														v1020 = bsl_r(v1008, ceq_r(v1018, R([vdupq_n_u32(0); 1])), splat(if v1014 { u32::MAX } else { 0 }));
														v1022 = v1020;
														break 'b101;
													}
												}
												'b126: {
													v1023 = v1022;
													v1024 = and_r(v1008, v1023);
													v1025 = bic_r(v1008, v1024);
													v1026 = bic_r(v1025, v269);
													v1027 = any(&v1026);
													if v1027 {
														v1030 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1031 = bsl_r(v1026, splat(v1030 as u32), v999);
														v1036 = bsl_r(v1026, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1031, v998), splat(3u32 as u32)))), v1000);
														v1038 = add64(splat64(v168 as u64), cat_w(v1036, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1036); stj_u32(v1026, orr_r(splat(1610612736u32 as u32), v1001), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1042 = bsl_r(v1026, add_r(v1001, splat(1u32 as u32)), v1001);
														(v1045, v1046, v1047) = (v1031, v1036, v1042);
														break 'b126;
													} else {
														(v1045, v1046, v1047) = (v999, v1000, v1001);
														break 'b126;
													}
												}
												v1048 = bic_r(v1008, v269);
												v1049 = any(&v1048);
												if v1049 {
													v1052 = bsl_r(v1048, add_r(v998, splat(1u32 as u32)), v998);
													(v997, v998, v999, v1000, v1001) = (v1048, v1052, v1045, v1046, v1047);
													continue 'l62;
												} else {
													v1004 = v1047;
													break 'b81;
												}
											} else {
												v1004 = v1001;
												break 'b81;
											}
										} else {
											v1004 = v1001;
											break 'b81;
										}
									}
									if v271 {
										'b116: {
											(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1004)[last(&v270)] as u32));
											if v271 {
												(v1059, v1060, v1061, v1062, v1063) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v840);
												'l115: loop {
													(v1069, v1070, v1071) = (v270, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1072 = any(&v1069);
															if v1072 {
																v1083 = clt_r(v1070, splat(v176 as u32));
																v1084 = and_r(v1069, v1083);
																v1085 = any(&v1084);
																if v1085 {
																	'b159: {
																		v1088 = (words1(v1070)[first(&v1084) & 7] as u32);
																		v1089 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1084, v156, v165, v168, v1088, v172, v174);
																		v1090 = (v1089 == v1059);
																		if v1090 {
																			v1093 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1084, v156, v165, v168, v1088, v172);
																			v1095 = bsl_r(v1084, ceq_r(v1093, R([vdupq_n_u32(0); 1])), splat(if v1090 { u32::MAX } else { 0 }));
																			v1098 = v1095;
																			break 'b159;
																		} else {
																			v1098 = splat(if v1090 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1099 = v1098;
																	v1100 = and_r(v1084, v1099);
																	v1102 = bsl_r(v1100, add_r(v1071, splat(1u32 as u32)), v1071);
																	v1103 = bic_r(v1084, v269);
																	v1104 = any(&v1103);
																	if v1104 {
																		v1107 = bsl_r(v1103, add_r(v1070, splat(1u32 as u32)), v1070);
																		(v1069, v1070, v1071) = (v1103, v1107, v1102);
																		continue 'l127;
																	} else {
																		v1074 = v1102;
																		break 'b144;
																	}
																} else {
																	v1074 = v1071;
																	break 'b144;
																}
															} else {
																v1074 = v1071;
																break 'b144;
															}
														}
														'b161: {
															v1076 = ceq_r(v1074, splat(0u32 as u32));
															v1077 = and_r(v270, v1076);
															v1078 = bic_r(v270, v1077);
															v1079 = bic_r(v1078, v269);
															v1080 = any(&v1079);
															if v1080 {
																v1114 = (((v101.wrapping_add((((5u32.wrapping_add(v1059) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1079, v87, v1114);
																v1116 = (words1(v1074)[first(&v1079) & 7] as u32);
																v1117 = i409b5f9c9863f9d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1079, v1115, v1116);
																v1119 = ceq_r(v1117, splat(4294967295u32 as u32));
																v1120 = and_r(v1079, v1119);
																v1121 = bic_r(v1079, v1119);
																v1123 = bsl_r(v1121, v1117, bsl_r(v1120, splat(268435455u32 as u32), v1060));
																(v1131, v1132, v1133, v1134, v1135, v1136) = (v1079, splat(0u32 as u32), v1061, v1062, v1123, v1063);
																'l160: loop {
																	v1137 = any(&v1131);
																	if v1137 {
																		v1140 = clt_r(v1132, splat(v176 as u32));
																		v1141 = and_r(v1131, v1140);
																		v1142 = any(&v1141);
																		if v1142 {
																			'b202: {
																				v1145 = (words1(v1132)[first(&v1141) & 7] as u32);
																				v1146 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1141, v156, v165, v168, v1145, v172, v174);
																				v1147 = (v1146 != v1059);
																				if v1147 {
																					v1154 = splat(if v1147 { u32::MAX } else { 0 });
																					break 'b202;
																				} else {
																					v1151 = i3fa5fe4e00a6f23e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1141, v156, v165, v168, v1145, v172);
																					v1152 = bsl_r(v1141, v1151, splat(if v1147 { u32::MAX } else { 0 }));
																					v1154 = v1152;
																					break 'b202;
																				}
																			}
																			'b211: {
																				v1155 = v1154;
																				v1156 = and_r(v1141, v1155);
																				v1157 = bic_r(v1141, v1156);
																				v1158 = bic_r(v1157, v269);
																				v1159 = any(&v1158);
																				if v1159 {
																					v1162 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1163 = bsl_r(v1158, splat(v1162 as u32), v1133);
																					v1168 = bsl_r(v1158, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1163, v1132), splat(3u32 as u32)))), v1134);
																					v1170 = add64(splat64(v168 as u64), cat_w(v1168, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1168); stj_u32(v1158, orr_r(splat(1610612736u32 as u32), v1135), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1174 = cne_r(v1135, splat(268435455u32 as u32));
																					v1175 = and_r(v1158, v1174);
																					v1177 = bsl_r(v1175, add_r(v1135, splat(1u32 as u32)), v1135);
																					v1179 = bsl_w(v1175, add64(v1136, splat64(1u64 as u64)), v1136);
																					(v1182, v1183, v1184, v1185) = (v1163, v1168, v1177, v1179);
																					break 'b211;
																				} else {
																					(v1182, v1183, v1184, v1185) = (v1133, v1134, v1135, v1136);
																					break 'b211;
																				}
																			}
																			v1186 = bic_r(v1141, v269);
																			v1187 = any(&v1186);
																			if v1187 {
																				v1190 = bsl_r(v1186, add_r(v1132, splat(1u32 as u32)), v1132);
																				(v1131, v1132, v1133, v1134, v1135, v1136) = (v1186, v1190, v1182, v1183, v1184, v1185);
																				continue 'l160;
																			} else {
																				(v1126, v1127, v1128, v1129) = (v1123, v1182, v1183, v1185);
																				break 'b161;
																			}
																		} else {
																			(v1126, v1127, v1128, v1129) = (v1123, v1133, v1134, v1136);
																			break 'b161;
																		}
																	} else {
																		(v1126, v1127, v1128, v1129) = (v1123, v1133, v1134, v1136);
																		break 'b161;
																	}
																}
															} else {
																(v1126, v1127, v1128, v1129) = (v1060, v1061, v1062, v1063);
																break 'b161;
															}
														}
														if v271 {
															v1193 = v1059.wrapping_add(1u32);
															if v271 {
																if ((v1193 < 8u32)) {
																	(v1059, v1060, v1061, v1062, v1063) = (v1193, v1126, v1127, v1128, v1129);
																	continue 'l115;
																} else {
																	v1065 = v1129;
																	break 'b116;
																}
															} else {
																v1065 = v1129;
																break 'b116;
															}
														} else {
															v1065 = v1129;
															break 'b116;
														}
													}
												}
											} else {
												v1065 = v840;
												break 'b116;
											}
										}
										if v271 {
											v1201 = v251.wrapping_add(344u64);
											v1202 = (((v1201 as u64)) as *const u64).read_unaligned();
											(((v1201 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1202 as u64), v1065))[last(&v270)] as u64));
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
	}
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if344573cb2a06d5e(cx: Cx, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: u32;
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 1]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if36a8c103b3e3ffc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = ib1d0f399d8bdd4a5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, add_r(splat(v20 as u32), a2), v22);
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = iba4eca1e6333f56a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
				v45 = i9d9299b1413b41f2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v26, v24);
				v46 = ib1d0f399d8bdd4a5(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v44, v45);
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = iba4eca1e6333f56a(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v24, a2);
					v51 = cat_w(v50, R([vdupq_n_u32(0); 1]));
					v42 = v51;
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v58 = add_r(splat(v30 as u32), mul_r(splat(8u32 as u32), add_r(splat(v24.wrapping_mul(v32) as u32), a2)));
						v61 = ld_u64((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v58), 1);
						v42 = v61;
						break 'b3;
					} else {
						v67 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), add_r(splat(v24.wrapping_mul(v32.wrapping_add(1u32)) as u32), a2)));
						v70 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v0, v67), 1);
						v71 = cat_w(v70, R([vdupq_n_u32(0); 1]));
						v42 = v71;
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

