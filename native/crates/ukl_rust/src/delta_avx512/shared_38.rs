//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `drop_parts_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62cfb233c2ac48ff(cx: Cx) {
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
	i24f37576cbbca939(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_dict`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62f933c1c568c6f8(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v5: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: u64;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	v5 = k;
	v17 = fla(cx.fp as u64 + 8192, 64);
	v18 = add64(a0, splat64(84u64 as u64));
	v19 = lda_u32(v18, v5);
	v20 = lda_u64(a0, v5);
	v21 = fla(cx.fp as u64 + 15872, 64);
	{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15872)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 15876, 64);
	{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15876)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 15880, 64);
	{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15880)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 15884, 64);
	{ let i = words1(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64 + 15884)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 15888, 64);
	{ let i = words1(iota(0)); stj_u32(v5, v19, |j| (((cx.fp as u64 + 15888)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 15896, 64);
	{ let i = words1(iota(0)); stj_u64(v5, v20, |j| (((cx.fp as u64 + 15896)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 15904, 64);
	{ let i = words1(iota(0)); stj_u64(v5, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15904)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 15912, 64);
	{ let i = words1(iota(0)); stj_u64(v5, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15912)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 15920, 64);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15920)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 15928, 64);
	{ let i = words1(iota(0)); stj_u64(v5, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15928)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 17920, 64);
	cpy(at((cx.fp as u64 + 17920), iota(0), 64), at((cx.fp as u64 + 15872), iota(0), 64), &v5, 64);
	v43 = fla(cx.fp as u64 + 10240, 64);
	cpy(at((cx.fp as u64 + 10240), iota(0), 64), at((cx.fp as u64 + 17920), iota(0), 64), &v5, 64);
	cpy(at((cx.fp as u64 + 8192), iota(0), 64), at((cx.fp as u64 + 10240), iota(0), 64), &v5, 64);
	v47 = cne_r(lda_u8(add64(a0, splat64(88u64 as u64)), v5), R([vdupq_n_u32(0); 1]));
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
		v63 = cat_w(v62, R([vdupq_n_u32(0); 1]));
		v68 = add64(shr64(add64(mul64(v63, splat64(((v61 as u64)) as u64)), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v69 = (a1 as u64);
		v70 = add64(a0, splat64(160u64 as u64));
		v71 = lda_u32(v70, v54);
		v76 = add64(shr64(add64(mul64(splat64(v69 as u64), cat_w(v71, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
		v77 = add64(v68, v76);
		v79 = lda_u64(add64(a0, splat64(240u64 as u64)), v54);
		v81 = ge64(v77, v79);
		v82 = and_r(v54, v81);
		cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v82, 64);
		v84 = orr_r(v51, v82);
		v85 = bic_r(v54, v84);
		v86 = any(&v85);
		if v86 {
			{ let i = words1(iota(0)); stj_u32(v85, splat(5u32 as u32), |j| (((cx.fp as u64 + 8192)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v90 = fla(cx.fp as u64 + 8196, 64);
			v91 = lda_u32(v70, v85);
			{ let i = words1(iota(0)); stj_u32(v85, v91, |j| (((cx.fp as u64 + 8196)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v93 = fla(cx.fp as u64 + 8200, 64);
			{ let i = words1(iota(0)); stj_u32(v85, splat(v61 as u32), |j| (((cx.fp as u64 + 8200)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 8204, 64);
			{ let i = words1(iota(0)); stj_u32(v85, splat(a1 as u32), |j| (((cx.fp as u64 + 8204)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v97 = fla(cx.fp as u64 + 8240, 64);
			{ let i = words1(iota(0)); stj_u64(v85, v68, |j| (((cx.fp as u64 + 8240)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v99 = fla(cx.fp as u64 + 8248, 64);
			{ let i = words1(iota(0)); stj_u64(v85, v76, |j| (((cx.fp as u64 + 8248)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 8192), iota(0), 64), &v85, 64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i630c72a274f64383(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v86: u32;
	let mut v119: u32;
	let mut v122: i64;
	let mut v125: i32;
	let mut v129: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v158: bool;
	let mut v295: bool;
	let mut v103: u32;
	let mut v111: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v297: R<1>;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v174: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v308: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v186: bool;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: u32;
	let mut v330: u64;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v348: u64;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v355: u32;
	let mut v357: R<2>;
	let mut v360: u32;
	let mut v362: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v417: R<2>;
	let mut v418: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v429: u32;
	let mut v431: u64;
	let mut v433: R<2>;
	let mut v434: u64;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v998: bool;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: u32;
	let mut v217: u64;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: u32;
	let mut v382: u32;
	let mut v383: u32;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v442: R<2>;
	let mut v446: R<2>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: bool;
	let mut v228: R<2>;
	let mut v232: R<2>;
	let mut v270: R<1>;
	let mut v449: R<2>;
	let mut v450: u64;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v987: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<2>;
	let mut v1019: u32;
	let mut v1021: u64;
	let mut v1023: R<2>;
	let mut v1024: u64;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: bool;
	let mut v235: R<2>;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v1032: R<2>;
	let mut v1036: R<2>;
	let mut v243: R<2>;
	let mut v247: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v1039: R<2>;
	let mut v1040: u64;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v254: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<1>;
	let mut v500: R<1>;
	let mut v1047: R<2>;
	let mut v1051: R<2>;
	let mut v266: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v1054: R<2>;
	let mut v1056: R<2>;
	let mut v1058: u32;
	let mut v1059: u32;
	let mut v1060: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: bool;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v538: R<1>;
	let mut v539: R<2>;
	let mut v540: u32;
	let mut v541: u32;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: u64;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<1>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v1068: R<1>;
	let mut v1070: R<1>;
	let mut v1074: R<1>;
	let mut v1075: u32;
	let mut v1078: u64;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: bool;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v574: R<2>;
	let mut v578: R<2>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v1092: R<2>;
	let mut v1096: R<2>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v581: R<2>;
	let mut v582: u64;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v945: R<1>;
	let mut v949: R<1>;
	let mut v954: u32;
	let mut v955: u32;
	let mut v956: u32;
	let mut v957: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: bool;
	let mut v1099: u64;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v1185: R<1>;
	let mut v589: R<2>;
	let mut v593: R<2>;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v1106: R<2>;
	let mut v1110: R<2>;
	let mut v596: R<2>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: bool;
	let mut v973: u32;
	let mut v974: u32;
	let mut v975: u32;
	let mut v976: R<1>;
	let mut v978: R<1>;
	let mut v981: R<1>;
	let mut v1114: R<2>;
	let mut v1116: u32;
	let mut v1117: u32;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v618: u32;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v1126: R<1>;
	let mut v1128: R<1>;
	let mut v1130: R<2>;
	let mut v1131: R<1>;
	let mut v1132: R<2>;
	let mut v1133: R<1>;
	let mut v1140: R<1>;
	let mut v1141: u32;
	let mut v1144: u64;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: bool;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<1>;
	let mut v1152: R<2>;
	let mut v1156: R<2>;
	let mut v632: bool;
	let mut v1159: u64;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: bool;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v1166: R<2>;
	let mut v1170: R<2>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v638: R<1>;
	let mut v639: bool;
	let mut v1174: R<2>;
	let mut v1176: u32;
	let mut v1177: u32;
	let mut v1178: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v663: R<2>;
	let mut v665: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v682: bool;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v807: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v817: R<1>;
	let mut v818: u32;
	let mut v821: u64;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v695: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v684: R<2>;
	let mut v685: R<1>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v773: R<1>;
	let mut v829: R<2>;
	let mut v833: R<2>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v711: R<1>;
	let mut v712: R<2>;
	let mut v713: u32;
	let mut v714: u32;
	let mut v715: u32;
	let mut v718: R<2>;
	let mut v719: u64;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<2>;
	let mut v692: R<1>;
	let mut v836: u64;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v727: R<2>;
	let mut v731: R<2>;
	let mut v843: R<2>;
	let mut v847: R<2>;
	let mut v734: R<2>;
	let mut v735: u64;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v851: R<2>;
	let mut v854: R<2>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v742: R<2>;
	let mut v746: R<2>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v872: R<1>;
	let mut v873: u32;
	let mut v876: u64;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: bool;
	let mut v883: R<2>;
	let mut v884: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v764: R<2>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v896: R<2>;
	let mut v900: R<2>;
	let mut v887: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v769: R<1>;
	let mut v903: u64;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v910: R<2>;
	let mut v914: R<2>;
	let mut v918: R<2>;
	let mut v920: R<2>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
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
		if ((0u32 < v55)) {
			v75 = 0u32;
			'l3: loop {
				'b10: {
					v76 = any(&v9);
					if v76 {
						v86 = 0u32;
						'l9: loop {
							v87 = (cx.fp as u64 + 12544);
							i8170c066dd7211b0(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v86);
							v89 = (cx.fp as u64 + 62464);
							{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v87 as u64) as *mut u8, 32); }
							v91 = fla(cx.fp as u64 + 57344, 104);
							cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v9, 104);
							v93 = fla(cx.fp as u64 + 57392, 104);
							v94 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
							i5bba85ae48515a97(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v87, add_r(v94, splat(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32) as u32)));
							if v76 {
								v103 = v86.wrapping_add(1u32);
								if v76 {
									if ((v103 < 2u32)) {
										v86 = v103;
										continue 'l9;
									} else {
										break 'b10;
									}
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						}
					} else {
						break 'b10;
					}
				}
				if v76 {
					v111 = v75.wrapping_add(1u32);
					if v76 {
						if ((v111 < v55)) {
							v75 = v111;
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
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v57 == 2u32)) {
		v119 = v80.wrapping_add(8u32);
		v122 = (((v119 & ((!3u32)))) as i64);
		v125 = (((a1.wrapping_add(((v119 as u64))) as u64)) as *const i32).read_unaligned();
		v129 = (v122.wrapping_add((((v125 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		(v153, v154, v155, v156, v157) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), v20);
		'l11: loop {
			v158 = any(&v153);
			if v158 {
				v161 = clt_r(v154, splat(v59 as u32));
				v162 = and_r(v153, v161);
				v163 = any(&v162);
				if v163 {
					v168 = add_r(add_r(splat(v129 as u32), mul_r(v154, splat(24u32 as u32))), splat(16u32 as u32));
					v171 = cat_w(and_r(v168, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v174 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v162, v168), 1);
					v179 = bsl_r(v162, (lo::<1, 2>(add64(v171, mul64(sx64(v174), splat64((8i64 as i64) as u64))))), v155);
					(v182, v183, v184, v185) = (v162, splat(0u32 as u32), v156, v157);
					'l34: loop {
						'b48: {
							v186 = any(&v182);
							if v186 {
								v194 = clt_r(v183, splat(v61 as u32));
								v195 = and_r(v182, v194);
								v196 = any(&v195);
								if v196 {
									'b64: {
										v200 = add_r(v179, mul_r(v183, splat(64u32 as u32)));
										v201 = fla(cx.fp as u64 + 57344, 104);
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v195, 104);
										v203 = fla(cx.fp as u64 + 57384, 104);
										v204 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
										v205 = fla(cx.fp as u64 + 57440, 104);
										v206 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
										v213 = bsl_r(v195, add_r(v204, mul_r(add_r(mul_r(add_r(mul_r(v154, v206), v183), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v184);
										v214 = fla(cx.fp as u64 + 67840, 88);
										v215 = (words1(v213)[first(&v195)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v51, v215);
										v217 = (cx.fp as u64 + 76288);
										cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v217 as u64); 16], &v195, 88);
										v219 = fla(cx.fp as u64 + 59904, 248);
										v220 = (l64(v214)[first(&v195)] as u64);
										v222 = eq64(v214, splat64(v220 as u64));
										v223 = bic_r(v195, v222);
										v224 = any(&v223);
										if v224 {
											i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v214, 4294967295u32);
											v228 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v195, 248);
											break 'b64;
										} else {
											i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v220, 4294967295u32);
											v232 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v195, 248);
											break 'b64;
										}
									}
									'b73: {
										v235 = fla(cx.fp as u64 + 57856, 64);
										v236 = (l64(v219)[first(&v195)] as u64);
										v238 = eq64(v219, splat64(v236 as u64));
										v239 = bic_r(v195, v238);
										v240 = any(&v239);
										if v240 {
											i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v219);
											v243 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v195, 64);
											break 'b73;
										} else {
											i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v195, v236);
											v247 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v195, 64);
											break 'b73;
										}
									}
									v250 = fla(cx.fp as u64 + 70656, 64);
									cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v195, 64);
									v252 = fla(cx.fp as u64 + 13312, 64);
									cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v195, 64);
									v254 = (words1(v200)[first(&v195)] as u32);
									v255 = (words1(v154)[first(&v195)] as u32);
									v256 = (words1(v183)[first(&v195)] as u32);
									v257 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v195, a1, splat64(v50 as u64), v254, v252, 0u32, v255, 0u32, v256, a2);
									v259 = ceq_r(v257, R([vdupq_n_u32(0); 1]));
									v260 = and_r(v195, v259);
									v261 = orr_r(v185, v260);
									v262 = bic_r(v195, v261);
									v263 = any(&v262);
									if v263 {
										v266 = bsl_r(v262, add_r(v183, splat(1u32 as u32)), v183);
										(v182, v183, v184, v185) = (v262, v266, v213, v261);
										continue 'l34;
									} else {
										(v188, v189) = (v261, v213);
										break 'b48;
									}
								} else {
									(v188, v189) = (v185, v184);
									break 'b48;
								}
							} else {
								(v188, v189) = (v185, v184);
								break 'b48;
							}
						}
						v190 = bic_r(v162, v188);
						v191 = any(&v190);
						if v191 {
							v270 = bsl_r(v190, add_r(v154, splat(1u32 as u32)), v154);
							(v153, v154, v155, v156, v157) = (v190, v270, v179, v189, v188);
							continue 'l11;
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
	} else {
		v131 = v80.wrapping_add(32u32);
		v132 = (!7u32);
		v134 = (((v131 & v132)) as i64);
		v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
		v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v142 = v80.wrapping_add(40u32);
		v144 = (((v142 & v132)) as i64);
		v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
		v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		(v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
		'l12: loop {
			'b29: {
				v295 = any(&v273);
				if v295 {
					v302 = clt_r(v274, splat(v59 as u32));
					v303 = and_r(v273, v302);
					v304 = any(&v303);
					if v304 {
						'b52: {
							v308 = add_r(splat(v141 as u32), mul_r(v274, splat(136u32 as u32)));
							if ((v57 == 3u32)) {
								'b49: {
									v312 = add_r(splat(v55 as u32), v274);
									v313 = fla(cx.fp as u64 + 13568, 64);
									v314 = fla(cx.fp as u64 + 57344, 104);
									cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v303, 104);
									v316 = fla(cx.fp as u64 + 57384, 104);
									v317 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
									v318 = fla(cx.fp as u64 + 57440, 104);
									v319 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
									v326 = bsl_r(v303, add_r(v317, mul_r(add_r(mul_r(add_r(mul_r(v274, v319), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v275);
									v327 = fla(cx.fp as u64 + 17664, 88);
									v328 = (words1(v326)[first(&v303)] as u32);
									i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, v51, v328);
									v330 = (cx.fp as u64 + 60928);
									cpy(at((cx.fp as u64 + 17664), iota(0), 88), [(v330 as u64); 16], &v303, 88);
									v332 = add_r(splat(v59 as u32), v312);
									cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v303, 104);
									v334 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
									v335 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
									v342 = bsl_r(v303, add_r(v334, mul_r(add_r(mul_r(add_r(mul_r(v332, v335), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v276);
									v343 = add_r(v342, splat(56u32 as u32));
									v346 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v303, v343), 1);
									v347 = fla(cx.fp as u64 + 15616, 64);
									v348 = (l64(v327)[first(&v303)] as u64);
									v350 = eq64(v327, splat64(v348 as u64));
									v351 = bic_r(v303, v350);
									v352 = any(&v351);
									if v352 {
										v355 = (words1(v346)[first(&v303)] as u32);
										i5ea74602af5f223e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, v327, v355);
										v357 = fla(cx.fp as u64 + 80896, 64);
										cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 80896), iota(0), 64), &v303, 64);
										break 'b49;
									} else {
										v360 = (words1(v346)[first(&v303)] as u32);
										ib5afc88f8c91233b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, v348, v360);
										v362 = fla(cx.fp as u64 + 80896, 64);
										cpy(at((cx.fp as u64 + 15616), iota(0), 64), at((cx.fp as u64 + 80896), iota(0), 64), &v303, 64);
										break 'b49;
									}
								}
								cpy(at((cx.fp as u64 + 13568), iota(0), 64), at((cx.fp as u64 + 15616), iota(0), 64), &v303, 64);
								v366 = add_r(v308, splat(8u32 as u32));
								v367 = ld_u32(((cx.fp as u64 + 13568)) as *const u8, iota(0), 64);
								v369 = ceq_r(v367, splat(5u32 as u32));
								v370 = and_r(v303, v369);
								v371 = bic_r(v303, v369);
								v373 = bsl_r(v371, splat(0u32 as u32), bsl_r(v370, splat(2u32 as u32), v277));
								v374 = ld_u32(((cx.fp as u64 + 13568)) as *const u8, iota(0), 64);
								v376 = ceq_r(v374, splat(5u32 as u32));
								v377 = and_r(v303, v376);
								v378 = bic_r(v303, v376);
								v380 = bsl_r(v378, splat(0u32 as u32), bsl_r(v377, v312, v278));
								v381 = (words1(v366)[first(&v303)] as u32);
								v382 = (words1(v373)[first(&v303)] as u32);
								v383 = (words1(v274)[first(&v303)] as u32);
								v384 = (words1(v380)[first(&v303)] as u32);
								v385 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, a1, splat64(v50 as u64), v381, v313, v382, v383, v384, 0u32, a2);
								v387 = ceq_r(v385, R([vdupq_n_u32(0); 1]));
								v388 = and_r(v303, v387);
								v389 = orr_r(v279, v388);
								(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v389, v326, v342, v373, v380, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294);
								break 'b52;
							} else {
								if v304 {
									'b59: {
										v414 = fla(cx.fp as u64 + 13312, 64);
										v415 = fla(cx.fp as u64 + 57344, 104);
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v303, 104);
										v417 = fla(cx.fp as u64 + 57384, 104);
										v418 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
										v419 = fla(cx.fp as u64 + 57440, 104);
										v420 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
										v427 = bsl_r(v303, add_r(v418, mul_r(add_r(mul_r(add_r(mul_r(v274, v420), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v280);
										v428 = fla(cx.fp as u64 + 67840, 88);
										v429 = (words1(v427)[first(&v303)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v51, v429);
										v431 = (cx.fp as u64 + 76288);
										cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v431 as u64); 16], &v303, 88);
										v433 = fla(cx.fp as u64 + 59904, 248);
										v434 = (l64(v428)[first(&v303)] as u64);
										v436 = eq64(v428, splat64(v434 as u64));
										v437 = bic_r(v303, v436);
										v438 = any(&v437);
										if v438 {
											i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v428, 4294967295u32);
											v442 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v303, 248);
											break 'b59;
										} else {
											i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v434, 4294967295u32);
											v446 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v303, 248);
											break 'b59;
										}
									}
									'b71: {
										v449 = fla(cx.fp as u64 + 57856, 64);
										v450 = (l64(v433)[first(&v303)] as u64);
										v452 = eq64(v433, splat64(v450 as u64));
										v453 = bic_r(v303, v452);
										v454 = any(&v453);
										if v454 {
											i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v433);
											v457 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v303, 64);
											break 'b71;
										} else {
											i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v303, v450);
											v461 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v303, 64);
											break 'b71;
										}
									}
									'b80: {
										v464 = fla(cx.fp as u64 + 70656, 64);
										cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v303, 64);
										v466 = fla(cx.fp as u64 + 15360, 64);
										cpy(at((cx.fp as u64 + 15360), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v303, 64);
										cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 15360), iota(0), 64), &v303, 64);
										v469 = fla(cx.fp as u64 + 17408, 64);
										cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 13312), iota(0), 64), &v303, 64);
										v471 = fla(cx.fp as u64 + 19456, 64);
										cpy(at((cx.fp as u64 + 19456), iota(0), 64), at((cx.fp as u64 + 13312), iota(0), 64), &v303, 64);
										v473 = fla(cx.fp as u64 + 22528, 88);
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v303, 104);
										v475 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
										v476 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
										v483 = bsl_r(v303, add_r(v475, mul_r(add_r(mul_r(add_r(mul_r(v274, v476), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v281);
										v484 = fla(cx.fp as u64 + 25344, 88);
										v485 = (words1(v483)[first(&v303)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, v51, v485);
										v487 = (cx.fp as u64 + 60928);
										cpy(at((cx.fp as u64 + 25344), iota(0), 88), [(v487 as u64); 16], &v303, 88);
										cpy(at((cx.fp as u64 + 22528), iota(0), 88), at((cx.fp as u64 + 25344), iota(0), 88), &v303, 88);
										v490 = ie4a121053d49f7ca(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v303, splat64(v49 as u64), splat(v59 as u32), v274);
										v491 = (v63 > 16u32);
										if v491 {
											v493 = fla(cx.fp as u64 + 22536, 88);
											v494 = ld_u64(((cx.fp as u64 + 22536)) as *const u8, iota(0), 88);
											v495 = ld_u64(((cx.fp as u64 + 22528)) as *const u8, iota(0), 88);
											v497 = bsl_r(v303, ge64s(v494, v495), splat(if v491 { u32::MAX } else { 0 }));
											v500 = v497;
											break 'b80;
										} else {
											v500 = splat(if v491 { u32::MAX } else { 0 });
											break 'b80;
										}
									}
									'b88: {
										v501 = v500;
										v502 = and_r(v303, v501);
										v503 = fla(cx.fp as u64 + 22536, 88);
										v504 = ld_u64(((cx.fp as u64 + 22536)) as *const u8, iota(0), 88);
										v505 = v504;
										v506 = ld_u64(((cx.fp as u64 + 22528)) as *const u8, iota(0), 88);
										v511 = and_r(v500, ge64(sub64(v505, v506), splat64(262144u64 as u64)));
										v512 = and_r(v303, v511);
										v513 = any(&v512);
										if v513 {
											'b92: {
												v515 = fla(cx.fp as u64 + 28928, 12);
												zro(at((cx.fp as u64 + 28928), iota(0), 12), &v512, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(1u32 as u32), |j| (((cx.fp as u64 + 28928)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v518 = fla(cx.fp as u64 + 28932, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(3u32 as u32), |j| (((cx.fp as u64 + 28932)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v520 = fla(cx.fp as u64 + 28936, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(4u32 as u32), |j| (((cx.fp as u64 + 28936)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v522 = fla(cx.fp as u64 + 29440, 12);
												zro(at((cx.fp as u64 + 29440), iota(0), 12), &v512, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(3u32 as u32), |j| (((cx.fp as u64 + 29440)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v525 = fla(cx.fp as u64 + 29444, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(4u32 as u32), |j| (((cx.fp as u64 + 29444)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												v527 = fla(cx.fp as u64 + 29448, 12);
												{ let i = words1(iota(0)); stj_u32(v512, splat(6u32 as u32), |j| (((cx.fp as u64 + 29448)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
												cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v512, 104);
												v530 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
												v531 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
												v538 = bsl_r(v512, add_r(v530, mul_r(add_r(mul_r(add_r(mul_r(v274, v531), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v282);
												v539 = fla(cx.fp as u64 + 40192, 88);
												v540 = (words1(v274)[first(&v512)] as u32);
												v541 = (words1(v538)[first(&v512)] as u32);
												i13c7c5531c7e0776(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, a0, v540, 0u32, v63, v541);
												v543 = fla(cx.fp as u64 + 80384, 88);
												cpy(at((cx.fp as u64 + 40192), iota(0), 88), at((cx.fp as u64 + 80384), iota(0), 88), &v512, 88);
												v545 = fla(cx.fp as u64 + 32256, 248);
												v546 = (l64(v539)[first(&v512)] as u64);
												v548 = eq64(v539, splat64(v546 as u64));
												v549 = bic_r(v512, v548);
												v550 = any(&v549);
												if v550 {
													i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, v539, 4294967295u32);
													v574 = fla(cx.fp as u64 + 72704, 248);
													cpy(at((cx.fp as u64 + 32256), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v512, 248);
													break 'b92;
												} else {
													i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, v546, 4294967295u32);
													v578 = fla(cx.fp as u64 + 72704, 248);
													cpy(at((cx.fp as u64 + 32256), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v512, 248);
													break 'b92;
												}
											}
											'b104: {
												v581 = fla(cx.fp as u64 + 30208, 64);
												v582 = (l64(v545)[first(&v512)] as u64);
												v584 = eq64(v545, splat64(v582 as u64));
												v585 = bic_r(v512, v584);
												v586 = any(&v585);
												if v586 {
													i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, v545);
													v589 = fla(cx.fp as u64 + 70144, 64);
													cpy(at((cx.fp as u64 + 30208), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v512, 64);
													break 'b104;
												} else {
													i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v512, v582);
													v593 = fla(cx.fp as u64 + 70144, 64);
													cpy(at((cx.fp as u64 + 30208), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v512, 64);
													break 'b104;
												}
											}
											'b113: {
												v596 = fla(cx.fp as u64 + 57344, 64);
												cpy(at((cx.fp as u64 + 57344), iota(0), 64), at((cx.fp as u64 + 30208), iota(0), 64), &v512, 64);
												v598 = ld_u32(((cx.fp as u64 + 57344)) as *const u8, iota(0), 64);
												v600 = ceq_r(v598, splat(0u32 as u32));
												v601 = and_r(v512, v600);
												v602 = bic_r(v512, v600);
												v603 = bsl_w(v601, splat64(0u64 as u64), v283);
												v604 = fla(cx.fp as u64 + 57392, 64);
												v605 = ld_u64(((cx.fp as u64 + 57392)) as *const u8, iota(0), 64);
												v606 = fla(cx.fp as u64 + 57400, 64);
												v607 = ld_u64(((cx.fp as u64 + 57400)) as *const u8, iota(0), 64);
												v610 = bsl_w(v602, mul64(splat64(8u64 as u64), add64(v605, v607)), v603);
												v611 = bsl_w(v512, v610, v284);
												v612 = add64(v611, splat64(128u64 as u64));
												v613 = cne_r(v490, splat(0u32 as u32));
												v614 = v613;
												v615 = and_r(v512, v614);
												v616 = any(&v615);
												if v616 {
													v618 = (words1(v274)[first(&v615)] as u32);
													v619 = icee7553b5bb392b9(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v615, a0, v618, v63);
													v620 = bsl_r(v615, v619, v613);
													v623 = v620;
													break 'b113;
												} else {
													v623 = v613;
													break 'b113;
												}
											}
											(v625, v626, v627, v628, v629, v630, v631) = (v512, splat(0u32 as u32), v285, v286, v287, v612, splat(3u32 as u32));
											'l116: loop {
												'b124: {
													v632 = any(&v625);
													if v632 {
														v642 = clt_r(v626, splat(3u32 as u32));
														v643 = and_r(v625, v642);
														v644 = any(&v643);
														if v644 {
															'b131: {
																v647 = cgt_r(v626, splat(0u32 as u32));
																v649 = and_r(v647, ceq_r(v490, splat(0u32 as u32)));
																v650 = ceq_r(v626, splat(1u32 as u32));
																v655 = orr_r(v649, and_r(and_r(v650, cne_r(v490, splat(2u32 as u32))), v623));
																v656 = and_r(v643, v655);
																v657 = bic_r(v643, v656);
																v658 = bic_r(v657, v279);
																v659 = any(&v658);
																if v659 {
																	v663 = mul64(cat_w(v626, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v665 = lda_u32(add64(v515, v663), v658);
																	(v676, v677, v678, v679, v680, v681) = (v658, v665, v627, v628, v629, splat64(0u64 as u64));
																	'l130: loop {
																		'b142: {
																			v682 = any(&v676);
																			if v682 {
																				v695 = lda_u32(add64(v522, v663), v676);
																				v697 = clt_r(v677, v695);
																				v698 = and_r(v676, v697);
																				v699 = any(&v698);
																				if v699 {
																					'b148: {
																						cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v698, 104);
																						v703 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
																						v704 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
																						v711 = bsl_r(v698, add_r(v703, mul_r(add_r(mul_r(add_r(mul_r(v274, v704), splat(0u32 as u32)), splat(6u32 as u32)), v677), splat(128u32 as u32))), v678);
																						v712 = fla(cx.fp as u64 + 54016, 88);
																						v713 = (words1(v274)[first(&v698)] as u32);
																						v714 = (words1(v677)[first(&v698)] as u32);
																						v715 = (words1(v711)[first(&v698)] as u32);
																						i13c7c5531c7e0776(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, a0, v713, v714, v63, v715);
																						cpy(at((cx.fp as u64 + 54016), iota(0), 88), at((cx.fp as u64 + 80384), iota(0), 88), &v698, 88);
																						v718 = fla(cx.fp as u64 + 46080, 248);
																						v719 = (l64(v712)[first(&v698)] as u64);
																						v721 = eq64(v712, splat64(v719 as u64));
																						v722 = bic_r(v698, v721);
																						v723 = any(&v722);
																						if v723 {
																							i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, v712, 4294967295u32);
																							v727 = fla(cx.fp as u64 + 72704, 248);
																							cpy(at((cx.fp as u64 + 46080), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v698, 248);
																							break 'b148;
																						} else {
																							i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, v719, 4294967295u32);
																							v731 = fla(cx.fp as u64 + 72704, 248);
																							cpy(at((cx.fp as u64 + 46080), iota(0), 248), at((cx.fp as u64 + 72704), iota(0), 248), &v698, 248);
																							break 'b148;
																						}
																					}
																					'b154: {
																						v734 = fla(cx.fp as u64 + 44032, 64);
																						v735 = (l64(v718)[first(&v698)] as u64);
																						v737 = eq64(v718, splat64(v735 as u64));
																						v738 = bic_r(v698, v737);
																						v739 = any(&v738);
																						if v739 {
																							i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, v718);
																							v742 = fla(cx.fp as u64 + 70144, 64);
																							cpy(at((cx.fp as u64 + 44032), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v698, 64);
																							break 'b154;
																						} else {
																							i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v698, v735);
																							v746 = fla(cx.fp as u64 + 70144, 64);
																							cpy(at((cx.fp as u64 + 44032), iota(0), 64), at((cx.fp as u64 + 70144), iota(0), 64), &v698, 64);
																							break 'b154;
																						}
																					}
																					cpy(at((cx.fp as u64 + 57344), iota(0), 64), at((cx.fp as u64 + 44032), iota(0), 64), &v698, 64);
																					v750 = ld_u32(((cx.fp as u64 + 57344)) as *const u8, iota(0), 64);
																					v752 = ceq_r(v750, splat(0u32 as u32));
																					v753 = and_r(v698, v752);
																					v754 = bic_r(v698, v752);
																					v755 = bsl_w(v753, splat64(0u64 as u64), v679);
																					v756 = ld_u64(((cx.fp as u64 + 57392)) as *const u8, iota(0), 64);
																					v757 = ld_u64(((cx.fp as u64 + 57400)) as *const u8, iota(0), 64);
																					v760 = bsl_w(v754, mul64(splat64(8u64 as u64), add64(v756, v757)), v755);
																					v761 = bsl_w(v698, v760, v680);
																					v764 = bsl_w(v698, add64(v681, add64(v761, splat64(128u64 as u64))), v681);
																					v765 = bic_r(v698, v279);
																					v766 = any(&v765);
																					if v766 {
																						v769 = bsl_r(v765, add_r(v677, splat(1u32 as u32)), v677);
																						(v676, v677, v678, v679, v680, v681) = (v765, v769, v711, v760, v761, v764);
																						continue 'l130;
																					} else {
																						(v684, v685, v686, v687) = (v764, v711, v760, v761);
																						break 'b142;
																					}
																				} else {
																					(v684, v685, v686, v687) = (v681, v678, v679, v680);
																					break 'b142;
																				}
																			} else {
																				(v684, v685, v686, v687) = (v681, v678, v679, v680);
																				break 'b142;
																			}
																		}
																		v689 = lt64(v684, v630);
																		v690 = and_r(v658, v689);
																		v691 = bsl_w(v690, v684, v630);
																		v692 = bsl_r(v690, v626, v631);
																		(v668, v669, v670, v671, v672) = (v685, v686, v687, v691, v692);
																		break 'b131;
																	}
																} else {
																	(v668, v669, v670, v671, v672) = (v627, v628, v629, v630, v631);
																	break 'b131;
																}
															}
															v673 = bic_r(v643, v279);
															v674 = any(&v673);
															if v674 {
																v773 = bsl_r(v673, add_r(v626, splat(1u32 as u32)), v626);
																(v625, v626, v627, v628, v629, v630, v631) = (v673, v773, v668, v669, v670, v671, v672);
																continue 'l116;
															} else {
																(v634, v635, v636, v637) = (v672, v668, v669, v670);
																break 'b124;
															}
														} else {
															(v634, v635, v636, v637) = (v631, v627, v628, v629);
															break 'b124;
														}
													} else {
														(v634, v635, v636, v637) = (v631, v627, v628, v629);
														break 'b124;
													}
												}
												v638 = bic_r(v512, v279);
												v639 = any(&v638);
												if v639 {
													cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v638, 104);
													v777 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
													v778 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
													v785 = bsl_r(v638, add_r(v777, mul_r(add_r(mul_r(add_r(mul_r(v274, v778), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v288);
													v786 = add_r(v785, splat(88u32 as u32));
													v789 = ld_u32((0u64.wrapping_add((v51 as u64))) as *const u8, ix_on(v638, v786), 1);
													v790 = cne_r(v789, splat(0u32 as u32));
													v791 = clt_r(v634, splat(3u32 as u32));
													v792 = ceq_r(v634, splat(1u32 as u32));
													v798 = and_r(v791, ceq_r(and_r(and_r(v792, cne_r(v490, splat(2u32 as u32))), v790), R([vdupq_n_u32(0); 1])));
													v799 = and_r(v638, v798);
													v800 = any(&v799);
													if v800 {
														'b143: {
															v803 = fla(cx.fp as u64 + 43520, 64);
															v806 = add64(v515, mul64(cat_w(v634, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v807 = lda_u32(v806, v799);
															cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v799, 104);
															v809 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
															v810 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
															v817 = bsl_r(v799, add_r(v809, mul_r(add_r(mul_r(add_r(mul_r(v274, v810), splat(0u32 as u32)), splat(6u32 as u32)), v807), splat(128u32 as u32))), v289);
															v818 = (words1(v817)[first(&v799)] as u32);
															i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v51, v818);
															cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v431 as u64); 16], &v799, 88);
															v821 = (l64(v428)[first(&v799)] as u64);
															v823 = eq64(v428, splat64(v821 as u64));
															v824 = bic_r(v799, v823);
															v825 = any(&v824);
															if v825 {
																i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v428, 4294967295u32);
																v829 = fla(cx.fp as u64 + 88064, 248);
																cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v799, 248);
																break 'b143;
															} else {
																i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v821, 4294967295u32);
																v833 = fla(cx.fp as u64 + 88064, 248);
																cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v799, 248);
																break 'b143;
															}
														}
														'b149: {
															v836 = (l64(v433)[first(&v799)] as u64);
															v838 = eq64(v433, splat64(v836 as u64));
															v839 = bic_r(v799, v838);
															v840 = any(&v839);
															if v840 {
																i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v433);
																v843 = fla(cx.fp as u64 + 85504, 64);
																cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v799, 64);
																break 'b149;
															} else {
																i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v799, v836);
																v847 = fla(cx.fp as u64 + 85504, 64);
																cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v799, 64);
																break 'b149;
															}
														}
														'b157: {
															cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v799, 64);
															v851 = fla(cx.fp as u64 + 45568, 64);
															cpy(at((cx.fp as u64 + 45568), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v799, 64);
															cpy(at((cx.fp as u64 + 43520), iota(0), 64), at((cx.fp as u64 + 45568), iota(0), 64), &v799, 64);
															v854 = fla(cx.fp as u64 + 47616, 64);
															v855 = v792;
															v856 = and_r(v799, v855);
															v857 = bic_r(v799, v855);
															v858 = bsl_w(v856, v803, v290);
															v859 = any(&v857);
															if v859 {
																'b160: {
																	v861 = lda_u32(v806, v857);
																	v862 = add_r(v861, splat(1u32 as u32));
																	cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v857, 104);
																	v864 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
																	v865 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
																	v872 = bsl_r(v857, add_r(v864, mul_r(add_r(mul_r(add_r(mul_r(v274, v865), splat(0u32 as u32)), splat(6u32 as u32)), v862), splat(128u32 as u32))), v291);
																	v873 = (words1(v872)[first(&v857)] as u32);
																	i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v51, v873);
																	cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v431 as u64); 16], &v857, 88);
																	v876 = (l64(v428)[first(&v857)] as u64);
																	v878 = eq64(v428, splat64(v876 as u64));
																	v879 = bic_r(v857, v878);
																	v880 = any(&v879);
																	if v880 {
																		i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v428, 4294967295u32);
																		v896 = fla(cx.fp as u64 + 88064, 248);
																		cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v857, 248);
																		break 'b160;
																	} else {
																		i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v876, 4294967295u32);
																		v900 = fla(cx.fp as u64 + 88064, 248);
																		cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v857, 248);
																		break 'b160;
																	}
																}
																'b165: {
																	v903 = (l64(v433)[first(&v857)] as u64);
																	v905 = eq64(v433, splat64(v903 as u64));
																	v906 = bic_r(v857, v905);
																	v907 = any(&v906);
																	if v907 {
																		i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v433);
																		v910 = fla(cx.fp as u64 + 85504, 64);
																		cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v857, 64);
																		break 'b165;
																	} else {
																		i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v857, v903);
																		v914 = fla(cx.fp as u64 + 85504, 64);
																		cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v857, 64);
																		break 'b165;
																	}
																}
																cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v857, 64);
																v918 = fla(cx.fp as u64 + 49664, 64);
																cpy(at((cx.fp as u64 + 49664), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v857, 64);
																v920 = bsl_w(v857, v918, v858);
																(v883, v884) = (v920, v872);
																break 'b157;
															} else {
																(v883, v884) = (v858, v291);
																break 'b157;
															}
														}
														cpy(at((cx.fp as u64 + 47616), iota(0), 64), l64(v883), &v799, 64);
														v887 = (words1(cne_r(v634, splat(1u32 as u32)))[first(&v799)] != 0);
														v888 = i0c1705f55175661c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v799, v803, v854, v887);
														v889 = i0c1705f55175661c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v799, v414, v414, false);
														v891 = lt64(v888, v889);
														v892 = and_r(v799, v891);
														v893 = any(&v892);
														if v893 {
															cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v892, 64);
															cpy(at((cx.fp as u64 + 19456), iota(0), 64), at((cx.fp as u64 + 47616), iota(0), 64), &v892, 64);
															v924 = and_r(v892, v855);
															v925 = bic_r(v892, v855);
															v927 = bsl_r(v925, splat(18u32 as u32), bsl_r(v924, splat(0u32 as u32), v292));
															v928 = bsl_r(v892, v927, splat(0u32 as u32));
															v930 = ceq_r(v634, splat(0u32 as u32));
															v931 = and_r(v892, v930);
															v932 = bic_r(v892, v930);
															v934 = bsl_r(v932, splat(1u32 as u32), bsl_r(v931, splat(0u32 as u32), v293));
															v935 = bsl_r(v892, v934, splat(0u32 as u32));
															v936 = lda_u32(v806, v892);
															v937 = bsl_r(v892, v936, splat(0u32 as u32));
															v938 = bsl_r(v924, splat(0u32 as u32), v294);
															v939 = lda_u32(v806, v925);
															v941 = bsl_r(v925, add_r(v939, splat(1u32 as u32)), v938);
															v942 = bsl_r(v892, v941, splat(0u32 as u32));
															(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (v928, v935, v937, v942, v538, v610, v611, v635, v636, v637, v785, v817, v883, v884, v927, v934, v941);
															break 'b88;
														} else {
															(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v538, v610, v611, v635, v636, v637, v785, v817, v883, v884, v292, v293, v294);
															break 'b88;
														}
													} else {
														(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v538, v610, v611, v635, v636, v637, v785, v289, v290, v291, v292, v293, v294);
														break 'b88;
													}
												} else {
													(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v538, v610, v611, v635, v636, v637, v288, v289, v290, v291, v292, v293, v294);
													break 'b88;
												}
											}
										} else {
											(v553, v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294);
											break 'b88;
										}
									}
									v570 = bic_r(v303, v279);
									v571 = any(&v570);
									if v571 {
										v945 = add_r(v308, splat(0u32 as u32));
										{ let i = words1(v945); stj_u32(v570, v553, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v949 = add_r(v308, splat(4u32 as u32));
										{ let i = words1(v949); stj_u32(v570, v554, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v954 = (words1(add_r(v308, splat(8u32 as u32)))[first(&v570)] as u32);
										v955 = (words1(v274)[first(&v570)] as u32);
										v956 = (words1(v555)[first(&v570)] as u32);
										v957 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v570, a1, splat64(v50 as u64), v954, v469, 0u32, v955, v956, 0u32, a2);
										v959 = ceq_r(v957, R([vdupq_n_u32(0); 1]));
										v960 = and_r(v570, v959);
										v961 = orr_r(v279, v960);
										v962 = bic_r(v570, v961);
										v963 = any(&v962);
										if v963 {
											'b110: {
												v966 = cne_r(v553, splat(0u32 as u32));
												v967 = v966;
												v968 = and_r(v962, v967);
												v969 = any(&v968);
												if v969 {
													v973 = (words1(add_r(v308, splat(72u32 as u32)))[first(&v968)] as u32);
													v974 = (words1(v274)[first(&v968)] as u32);
													v975 = (words1(v556)[first(&v968)] as u32);
													v976 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v968, a1, splat64(v50 as u64), v973, v471, 0u32, v974, v975, 0u32, a2);
													v978 = bsl_r(v968, ceq_r(v976, R([vdupq_n_u32(0); 1])), v966);
													v981 = v978;
													break 'b110;
												} else {
													v981 = v966;
													break 'b110;
												}
											}
											v982 = v981;
											v983 = and_r(v962, v982);
											v984 = orr_r(v961, v983);
											(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v984, v275, v276, v277, v278, v427, v483, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569);
											break 'b52;
										} else {
											(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v961, v275, v276, v277, v278, v427, v483, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569);
											break 'b52;
										}
									} else {
										(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v279, v275, v276, v277, v278, v427, v483, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568, v569);
										break 'b52;
									}
								} else {
									(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410) = (v279, v275, v276, v277, v278, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294);
									break 'b52;
								}
							}
						}
						v411 = bic_r(v303, v391);
						v412 = any(&v411);
						if v412 {
							v987 = bsl_r(v411, add_r(v274, splat(1u32 as u32)), v274);
							(v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294) = (v411, v987, v392, v393, v394, v395, v391, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410);
							continue 'l12;
						} else {
							v297 = v391;
							break 'b29;
						}
					} else {
						v297 = v279;
						break 'b29;
					}
				} else {
					v297 = v279;
					break 'b29;
				}
			}
			v298 = bic_r(v9, v297);
			v299 = any(&v298);
			if v299 {
				(v992, v993, v994, v995, v996, v997) = (v298, splat(0u32 as u32), splat(v19 as u32), v297, splat(v19 as u32), splat(v19 as u32));
				'l45: loop {
					v998 = any(&v992);
					if v998 {
						v1001 = clt_r(v993, splat(v55 as u32));
						v1002 = and_r(v992, v1001);
						v1003 = any(&v1002);
						if v1003 {
							'b72: {
								v1007 = add_r(splat(v151 as u32), mul_r(v993, splat(200u32 as u32)));
								v1008 = add_r(v1007, splat(8u32 as u32));
								v1009 = fla(cx.fp as u64 + 57344, 104);
								cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v1002, 104);
								v1011 = fla(cx.fp as u64 + 57392, 104);
								v1012 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
								v1013 = mul_r(splat(2u32 as u32), v993);
								v1017 = bsl_r(v1002, add_r(v1012, mul_r(add_r(v1013, splat(0u32 as u32)), splat(128u32 as u32))), v994);
								v1018 = fla(cx.fp as u64 + 67840, 88);
								v1019 = (words1(v1017)[first(&v1002)] as u32);
								i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v51, v1019);
								v1021 = (cx.fp as u64 + 76288);
								cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1021 as u64); 16], &v1002, 88);
								v1023 = fla(cx.fp as u64 + 59904, 248);
								v1024 = (l64(v1018)[first(&v1002)] as u64);
								v1026 = eq64(v1018, splat64(v1024 as u64));
								v1027 = bic_r(v1002, v1026);
								v1028 = any(&v1027);
								if v1028 {
									i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v1018, 4294967295u32);
									v1032 = fla(cx.fp as u64 + 88064, 248);
									cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1002, 248);
									break 'b72;
								} else {
									i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v1024, 4294967295u32);
									v1036 = fla(cx.fp as u64 + 88064, 248);
									cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1002, 248);
									break 'b72;
								}
							}
							'b81: {
								v1039 = fla(cx.fp as u64 + 57856, 64);
								v1040 = (l64(v1023)[first(&v1002)] as u64);
								v1042 = eq64(v1023, splat64(v1040 as u64));
								v1043 = bic_r(v1002, v1042);
								v1044 = any(&v1043);
								if v1044 {
									i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v1023);
									v1047 = fla(cx.fp as u64 + 85504, 64);
									cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1002, 64);
									break 'b81;
								} else {
									i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1002, v1040);
									v1051 = fla(cx.fp as u64 + 85504, 64);
									cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1002, 64);
									break 'b81;
								}
							}
							'b91: {
								v1054 = fla(cx.fp as u64 + 70656, 64);
								cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1002, 64);
								v1056 = fla(cx.fp as u64 + 13312, 64);
								cpy(at((cx.fp as u64 + 13312), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1002, 64);
								v1058 = (words1(v1008)[first(&v1002)] as u32);
								v1059 = (words1(v993)[first(&v1002)] as u32);
								v1060 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1002, a1, splat64(v50 as u64), v1058, v1056, 1u32, v1059, 0u32, 0u32, a2);
								v1062 = ceq_r(v1060, R([vdupq_n_u32(0); 1]));
								v1063 = and_r(v1002, v1062);
								v1064 = orr_r(v995, v1063);
								v1065 = bic_r(v1002, v1064);
								v1066 = any(&v1065);
								if v1066 {
									'b95: {
										v1068 = add_r(v1007, splat(72u32 as u32));
										cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v1065, 104);
										v1070 = ld_u32(((cx.fp as u64 + 57392)) as *const u8, iota(0), 104);
										v1074 = bsl_r(v1065, add_r(v1070, mul_r(add_r(v1013, splat(1u32 as u32)), splat(128u32 as u32))), v996);
										v1075 = (words1(v1074)[first(&v1065)] as u32);
										i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v51, v1075);
										cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1021 as u64); 16], &v1065, 88);
										v1078 = (l64(v1018)[first(&v1065)] as u64);
										v1080 = eq64(v1018, splat64(v1078 as u64));
										v1081 = bic_r(v1065, v1080);
										v1082 = any(&v1081);
										if v1082 {
											i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v1018, 4294967295u32);
											v1092 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1065, 248);
											break 'b95;
										} else {
											i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v1078, 4294967295u32);
											v1096 = fla(cx.fp as u64 + 88064, 248);
											cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1065, 248);
											break 'b95;
										}
									}
									'b107: {
										v1099 = (l64(v1023)[first(&v1065)] as u64);
										v1101 = eq64(v1023, splat64(v1099 as u64));
										v1102 = bic_r(v1065, v1101);
										v1103 = any(&v1102);
										if v1103 {
											i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v1023);
											v1106 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1065, 64);
											break 'b107;
										} else {
											i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1065, v1099);
											v1110 = fla(cx.fp as u64 + 85504, 64);
											cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1065, 64);
											break 'b107;
										}
									}
									cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1065, 64);
									v1114 = fla(cx.fp as u64 + 15360, 64);
									cpy(at((cx.fp as u64 + 15360), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1065, 64);
									v1116 = (words1(v1068)[first(&v1065)] as u32);
									v1117 = (words1(v993)[first(&v1065)] as u32);
									v1118 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1065, a1, splat64(v50 as u64), v1116, v1114, 1u32, v1117, 1u32, 0u32, a2);
									v1120 = ceq_r(v1118, R([vdupq_n_u32(0); 1]));
									v1121 = and_r(v1065, v1120);
									v1122 = orr_r(v1064, v1121);
									v1123 = bic_r(v1065, v1122);
									v1124 = any(&v1123);
									if v1124 {
										'b117: {
											v1126 = add_r(v1007, splat(136u32 as u32));
											v1128 = add_r(splat(v59.wrapping_add(v65) as u32), v993);
											cpy(at((cx.fp as u64 + 57344), iota(0), 104), [(v50 as u64); 16], &v1123, 104);
											v1130 = fla(cx.fp as u64 + 57384, 104);
											v1131 = ld_u32(((cx.fp as u64 + 57384)) as *const u8, iota(0), 104);
											v1132 = fla(cx.fp as u64 + 57440, 104);
											v1133 = ld_u32(((cx.fp as u64 + 57440)) as *const u8, iota(0), 104);
											v1140 = bsl_r(v1123, add_r(v1131, mul_r(add_r(mul_r(add_r(mul_r(v1128, v1133), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v997);
											v1141 = (words1(v1140)[first(&v1123)] as u32);
											i5e056cf64e049325(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v51, v1141);
											cpy(at((cx.fp as u64 + 67840), iota(0), 88), [(v1021 as u64); 16], &v1123, 88);
											v1144 = (l64(v1018)[first(&v1123)] as u64);
											v1146 = eq64(v1018, splat64(v1144 as u64));
											v1147 = bic_r(v1123, v1146);
											v1148 = any(&v1147);
											if v1148 {
												i5bceb8a8fa071697(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v1018, 4294967295u32);
												v1152 = fla(cx.fp as u64 + 88064, 248);
												cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1123, 248);
												break 'b117;
											} else {
												i269f630f24e2438e(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v1144, 4294967295u32);
												v1156 = fla(cx.fp as u64 + 88064, 248);
												cpy(at((cx.fp as u64 + 59904), iota(0), 248), at((cx.fp as u64 + 88064), iota(0), 248), &v1123, 248);
												break 'b117;
											}
										}
										'b125: {
											v1159 = (l64(v1023)[first(&v1123)] as u64);
											v1161 = eq64(v1023, splat64(v1159 as u64));
											v1162 = bic_r(v1123, v1161);
											v1163 = any(&v1162);
											if v1163 {
												i6eea2dee996d6f61(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v1023);
												v1166 = fla(cx.fp as u64 + 85504, 64);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1123, 64);
												break 'b125;
											} else {
												i010f5bc825e88640(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v1123, v1159);
												v1170 = fla(cx.fp as u64 + 85504, 64);
												cpy(at((cx.fp as u64 + 57856), iota(0), 64), at((cx.fp as u64 + 85504), iota(0), 64), &v1123, 64);
												break 'b125;
											}
										}
										cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v1123, 64);
										v1174 = fla(cx.fp as u64 + 17408, 64);
										cpy(at((cx.fp as u64 + 17408), iota(0), 64), at((cx.fp as u64 + 70656), iota(0), 64), &v1123, 64);
										v1176 = (words1(v1126)[first(&v1123)] as u32);
										v1177 = (words1(v1128)[first(&v1123)] as u32);
										v1178 = ib66c0eb8ffeb53d5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v1123, a1, splat64(v50 as u64), v1176, v1174, 0u32, v1177, 0u32, 0u32, a2);
										v1180 = ceq_r(v1178, R([vdupq_n_u32(0); 1]));
										v1181 = and_r(v1123, v1180);
										v1182 = orr_r(v1122, v1181);
										(v1085, v1086, v1087) = (v1182, v1074, v1140);
										break 'b91;
									} else {
										(v1085, v1086, v1087) = (v1122, v1074, v997);
										break 'b91;
									}
								} else {
									(v1085, v1086, v1087) = (v1064, v996, v997);
									break 'b91;
								}
							}
							v1088 = bic_r(v1002, v1085);
							v1089 = any(&v1088);
							if v1089 {
								v1185 = bsl_r(v1088, add_r(v993, splat(1u32 as u32)), v993);
								(v992, v993, v994, v995, v996, v997) = (v1088, v1185, v1017, v1085, v1086, v1087);
								continue 'l45;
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
		}
	}
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i630d5b4cd364b587(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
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
	v17 = fla(cx.fp as u64 + 3840, 32);
	v19 = ceq_r(a2, splat(0u32 as u32));
	v20 = bic_r(v0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v20, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words1(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 3860, 32);
	v32 = lda_u64(a0, v0);
	v34 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v35 = add_r(v34, a1);
	v37 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v39 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v49 = lda_u32(add64(v32, cat_w(add_r(add_r(v37, mul_r(add_r(mul_r(add_r(mul_r(v35, v39), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v49, a2), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v52 = fla(cx.fp as u64 + 3864, 32);
	v54 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v56 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v58 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, add_r(v54, mul_r(add_r(mul_r(v56, v58), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words1(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 32), &v0, 32);
	return ;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6315e90ecf1c90ff(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i587d812feee64ea5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i632d21e430f3fbc9(cx: Cx) {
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
	i32fa800d3bfc2cad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i633b0faf03d0d5f2(cx: Cx) {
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
	ic963ffd4748bc37a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6366ffd249b20f03(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: u64;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v173: R<1>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111)] as u64);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = i53ee305f0ca43704(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words1(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words1(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136)] as u64);
										v160 = (l64(v129)[first(&v136)] as u64);
										v161 = (l64(v84)[first(&v136)] as u64);
										v162 = (l64(v85)[first(&v136)] as u64);
										v163 = idc0b3cfafefa1213(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words1(v168)[first(&v120)] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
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
				i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6388ad1f10de0491(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	'b3: {
		v0 = k;
		v13 = mul_r(splat(8u32 as u32), a3);
		v16 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(1u32 as u32))));
		v19 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v16), 1);
		v21 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v19)));
		v24 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(4u32 as u32))));
		v27 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v24), 1);
		v30 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(2u32 as u32))));
		v33 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v30), 1);
		v35 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v33)));
		v38 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(6u32 as u32))));
		v41 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v38), 1);
		v44 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(7u32 as u32))));
		v47 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v44), 1);
		v50 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v13, splat(3u32 as u32))));
		v53 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v50), 1);
		v55 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v53)));
		v56 = fla(cx.fp as u64 + 6400, 168);
		v57 = (l64(v21)[first(&v0)] as u64);
		v59 = eq64(v21, splat64(v57 as u64));
		v60 = bic_r(v0, v59);
		v61 = (l64(v35)[first(&v0)] as u64);
		v63 = eq64(v35, splat64(v61 as u64));
		v64 = bic_r(v0, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(v55)[first(&v0)] as u64);
		v68 = eq64(v55, splat64(v66 as u64));
		v69 = bic_r(v0, v68);
		v70 = orr_r(v65, v69);
		v71 = any(&v70);
		if v71 {
			iae9cb95ec8f27fba(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v21, v27, v35, v41, v47, v55, splat64(a2 as u64));
			v74 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		} else {
			i223060d6755ad94a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v57, v27, v61, v41, v47, v66, a2);
			v78 = fla(cx.fp as u64 + 24576, 168);
			cpy(at((cx.fp as u64 + 6400), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v0, 168);
			break 'b3;
		}
	}
	v81 = fla(cx.fp as u64 + 11776, 168);
	cpy(at((cx.fp as u64 + 11776), iota(0), 168), at((cx.fp as u64 + 6400), iota(0), 168), &v0, 168);
	return ;
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63cf965aaa6ce050(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i16850dd2a17c6d9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `probe_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64088c01dd904585(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla(cx.fp as u64 + 6400, 352);
	v7 = fla(cx.fp as u64 + 17664, 352);
	i96ffa2f04516754e(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = fla(cx.fp as u64 + 57856, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 57856), iota(0), 352), &v0, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v12 = fla(cx.fp as u64 + 6700, 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64 + 6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 6680, 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64 + 6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6664, 352);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 29184, 352);
	cpy(at((cx.fp as u64 + 29184), iota(0), 352), at((cx.fp as u64 + 6400), iota(0), 352), &v0, 352);
	return ;
}

/// `cand_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i641b6a1efdc59cc0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = clt_r(a4, splat(v12 as u32));
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = i06aa7d927c0f3886(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i272d7a7c603f9894(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `wv_held_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6445761c6da8446d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v60: R<1>;
	'b3: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a3)[first(&v0)] as u64);
		v31 = eq64(a3, splat64(v29 as u64));
		v32 = bic_r(v0, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a4)[first(&v0)] as u64);
		v36 = eq64(a4, splat64(v34 as u64));
		v37 = bic_r(v0, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a5)[first(&v0)] as u64);
		v41 = eq64(a5, splat64(v39 as u64));
		v42 = bic_r(v0, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a6)[first(&v0)] as u64);
		v46 = eq64(a6, splat64(v44 as u64));
		v47 = bic_r(v0, v46);
		v48 = orr_r(v43, v47);
		v49 = any(&v48);
		if v49 {
			v57 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v58 = i890e1ca9397baf44(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v57);
			v62 = v58;
			break 'b3;
		} else {
			v60 = if0766ad5c08ccfe3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, v19, v24, v29, v34, v39, v44, a7, a8, a9);
			v62 = v60;
			break 'b3;
		}
	}
	return v62;
}

