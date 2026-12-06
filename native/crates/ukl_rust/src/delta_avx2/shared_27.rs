//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i546d70822bccdb63(cx: Cx) {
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
	i383cec3960433896(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54d657ec6697134e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v40: u64;
	let mut v41: bool;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v149: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v172: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v197: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v199: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v200: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v288: bool;
	let mut v235: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<2>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v326: R<1>;
	let mut v339: bool;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v362: bool;
	let mut v402: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v404: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v432: R<1>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v508: R<1>;
	let mut v447: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<2>;
	let mut v456: u64;
	let mut v461: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: u64;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v464: u32;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v529: R<2>;
	let mut v533: R<2>;
	let mut v546: bool;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v556: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v548: R<1>;
	let mut v476: u32;
	let mut v564: R<2>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: u32;
	let mut v579: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v580: bool;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v582: R<1>;
	let mut v597: R<2>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v604: R<2>;
	let mut v606: u64;
	let mut v611: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v614: u32;
	let mut v621: R<1>;
	let mut v622: u32;
	let mut v623: R<2>;
	let mut v619: R<1>;
	let mut v624: bool;
	let mut v631: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v626: R<2>;
	let mut v647: u32;
	let mut v638: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v627: R<2>;
	let mut v629: R<1>;
	let mut v644: u32;
	'b4: {
		v11 = k;
		v32 = 0u32;
		v33 = 0u64;
		v40 = 0u64;
		v41 = false;
		v42 = (l64(a0)[first(&v11) & 7] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v11, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
			(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v11, v49, splat64(v40 as u64), splat64(v40 as u64), splat64(v40 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v41 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v67 = any(&v55);
				if v67 {
					v70 = cne_r(v56, splat(4294967295u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b11: {
							v75 = fla((fp as u64).wrapping_add(768), 80);
							v76 = fla((fp as u64).wrapping_add(3328), 80);
							v77 = (l64(a0)[first(&v71) & 7] as u64);
							v79 = eq64(a0, splat64(v77 as u64));
							v80 = bic_r(v71, v79);
							v81 = any(&v80);
							if v81 {
								icf935a467d784e4e(cx, fp.wrapping_add(9728), v71, a0, v56);
								v85 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v71, 80);
								break 'b11;
							} else {
								i835d92126de305a2(cx, fp.wrapping_add(9728), v71, v77, v56);
								v89 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v71, 80);
								break 'b11;
							}
						}
						cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3328), &v71, 80);
						v94 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v96 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v98 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v100 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v106 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v108 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v110 = cne_r(ld_u8(((fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v111 = bsl_w(v71, v94, v57);
						v112 = bsl_w(v71, v96, v58);
						v113 = bsl_w(v71, v98, v59);
						v114 = bsl_r(v71, v100, v60);
						v115 = bsl_r(v71, v102, v61);
						v116 = bsl_r(v71, v104, v62);
						v117 = bsl_r(v71, v106, v63);
						v118 = bsl_r(v71, v108, v64);
						v119 = bsl_r(v71, v110, v65);
						v120 = sub_r(v116, v115);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(3328), iota(0), 80), &v71, 80);
						v124 = ceq_r(v120, splat(0u32 as u32));
						v125 = and_r(v71, v124);
						v126 = bic_r(v71, v125);
						v127 = any(&v126);
						if v127 {
							'b18: {
								v129 = v119;
								v130 = and_r(v126, v129);
								v131 = any(&v130);
								if v131 {
									'b19: {
										v134 = add64(a0, splat64(304u64 as u64));
										v135 = lda_u32(v134, v130);
										v137 = cne_r(v135, splat(0u32 as u32));
										v138 = and_r(v130, v137);
										v139 = bic_r(v130, v137);
										v140 = any(&v138);
										if v140 {
											v149 = lda_u64(add64(a0, splat64(280u64 as u64)), v138);
											v157 = lda_u64(add64(v111, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v149, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v138);
											v160 = v157;
											break 'b19;
										} else {
											v160 = splat64(v33 as u64);
											break 'b19;
										}
									}
									v161 = bsl_w(v139, splat64(0u64 as u64), v160);
									v163 = eq64(v161, splat64(0u64 as u64));
									v164 = and_r(v130, v163);
									v166 = bsl_r(v164, add_r(v66, v120), v66);
									v167 = orr_r(v125, v164);
									v168 = bic_r(v130, v167);
									v169 = any(&v168);
									if v169 {
										v172 = lda_u32(add64(v111, splat64(632u64 as u64)), v168);
										v179 = mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v172, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v180 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(9728), v168, a0, 0u32);
										v191 = lda_u32(add64(v111, add64(v161, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v180, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v172)), R([vdupq_n_u32(0); 1])))), v168);
										(v194, v195, v196) = (v168, v191, v166);
										'l26: loop {
											'b34: {
												v197 = any(&v194);
												if v197 {
													v203 = cne_r(v195, splat(0u32 as u32));
													v204 = and_r(v194, v203);
													v205 = any(&v204);
													if v205 {
														'b41: {
															v209 = sub_r(add_r(v115, v195), splat(1u32 as u32));
															v210 = lda_u32(v134, v204);
															v211 = i704186f7687b117e(cx, fp.wrapping_add(9728), v204, a0, v75, v209, v210);
															v212 = ceq_r(v211, splat((0i64 as i32) as u32));
															v213 = v212;
															v214 = and_r(v204, v213);
															v215 = any(&v214);
															if v215 {
																v218 = i5f49740f5d225c3d(cx, fp.wrapping_add(9728), v214, a0, v75, v209);
																v220 = bsl_r(v214, ceq_r(v218, R([vdupq_n_u32(0); 1])), v212);
																v223 = v220;
																break 'b41;
															} else {
																v223 = v212;
																break 'b41;
															}
														}
														v224 = v223;
														v225 = and_r(v204, v224);
														v227 = bsl_r(v225, add_r(v196, splat(1u32 as u32)), v196);
														if v205 {
															v235 = lda_u32(add64(v111, add64(v179, cat_w(mul_r(splat(4u32 as u32), sub_r(v195, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v204);
															(v194, v195, v196) = (v204, v235, v227);
															continue 'l26;
														} else {
															v199 = v227;
															break 'b34;
														}
													} else {
														v199 = v196;
														break 'b34;
													}
												} else {
													v199 = v196;
													break 'b34;
												}
											}
											v200 = orr_r(v167, v168);
											(v143, v144) = (v200, v199);
											break 'b18;
										}
									} else {
										(v143, v144) = (v167, v166);
										break 'b18;
									}
								} else {
									(v143, v144) = (v125, v66);
									break 'b18;
								}
							}
							v145 = bic_r(v126, v143);
							v146 = any(&v145);
							if v146 {
								'b27: {
									v238 = add64(a0, splat64(304u64 as u64));
									v239 = lda_u32(v238, v145);
									v240 = cne_r(v239, splat(0u32 as u32));
									v241 = v240;
									v242 = and_r(v145, v241);
									v243 = any(&v242);
									if v243 {
										v246 = i7f33381453c12f72(cx, fp.wrapping_add(9728), v242, a0, v56);
										v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 1])), v240);
										v251 = v248;
										break 'b27;
									} else {
										v251 = v240;
										break 'b27;
									}
								}
								v252 = v251;
								v253 = and_r(v145, v252);
								v254 = orr_r(v143, v253);
								v255 = bic_r(v145, v254);
								v256 = any(&v255);
								if v256 {
									v258 = ic62bd7fe4f63de83(cx, fp.wrapping_add(9728), v255, a0, v75);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = add64(a0, splat64(332u64 as u64));
									v262 = lda_u32(v261, v260);
									v263 = add64(a0, splat64(328u64 as u64));
									v264 = lda_u32(v263, v260);
									v267 = bsl_r(v260, add_r(v144, sub_r(v262, v264)), v144);
									v268 = orr_r(v254, v260);
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										v273 = lda_u32(v238, v269);
										v275 = ceq_r(v273, splat(0u32 as u32));
										v276 = and_r(v269, v275);
										v278 = bsl_r(v276, add_r(v267, v120), v267);
										v279 = orr_r(v268, v276);
										v280 = bic_r(v269, v279);
										v281 = any(&v280);
										if v281 {
											(v286, v287) = (v280, splat(0u32 as u32));
											'l42: loop {
												'b49: {
													v288 = any(&v286);
													if v288 {
														'b50: {
															v296 = lda_u32(v238, v286);
															v297 = clt_r(v287, v296);
															v299 = and_r(v297, clt_r(v287, v118));
															v300 = v299;
															v301 = and_r(v286, v300);
															v302 = any(&v301);
															if v302 {
																v307 = lda_u8(add64(v112, cat_w(v287, R([vdupq_n_u32(0); 1]))), v301);
																v308 = v307;
																v310 = lda_u64(add64(a0, splat64(280u64 as u64)), v301);
																v317 = bsl_r(v301, ceq_r(v308, and_r((lo::<1, 2>(shrv64(v310, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v299);
																v320 = v317;
																break 'b50;
															} else {
																v320 = v299;
																break 'b50;
															}
														}
														v321 = v320;
														v322 = and_r(v286, v321);
														v323 = any(&v322);
														if v323 {
															v326 = bsl_r(v322, add_r(v287, splat(1u32 as u32)), v287);
															(v286, v287) = (v322, v326);
															continue 'l42;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												}
												'b56: {
													v290 = lda_u32(v238, v280);
													v292 = ceq_r(v287, v290);
													v293 = and_r(v280, v292);
													v294 = any(&v293);
													if v294 {
														(v336, v337, v338) = (v293, v115, v116);
														'l55: loop {
															'b63: {
																v339 = any(&v336);
																if v339 {
																	v342 = clt_r(v337, v338);
																	v343 = and_r(v336, v342);
																	v344 = any(&v343);
																	if v344 {
																		v348 = R([{ let r = 0usize; vshlq_u32(add_r(v337, v338).0[r], vdupq_n_s32(-1)) }]);
																		v349 = i704186f7687b117e(cx, fp.wrapping_add(9728), v343, a0, v75, v348, v287);
																		v351 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v349.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																		v352 = and_r(v343, v351);
																		v353 = bic_r(v343, v351);
																		v355 = bsl_r(v352, add_r(v348, splat(1u32 as u32)), v337);
																		v356 = bsl_r(v353, v348, v338);
																		(v336, v337, v338) = (v343, v355, v356);
																		continue 'l55;
																	} else {
																		(v359, v360, v361) = (v293, v337, v116);
																		break 'b63;
																	}
																} else {
																	(v359, v360, v361) = (v293, v337, v116);
																	break 'b63;
																}
															}
															'l63: loop {
																'b71: {
																	v362 = any(&v359);
																	if v362 {
																		v370 = clt_r(v360, v361);
																		v371 = and_r(v359, v370);
																		v372 = any(&v371);
																		if v372 {
																			v376 = R([{ let r = 0usize; vshlq_u32(add_r(v360, v361).0[r], vdupq_n_s32(-1)) }]);
																			v377 = i704186f7687b117e(cx, fp.wrapping_add(9728), v371, a0, v75, v376, v287);
																			v379 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v377.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																			v380 = and_r(v371, v379);
																			v381 = bic_r(v371, v379);
																			v383 = bsl_r(v380, add_r(v376, splat(1u32 as u32)), v360);
																			v384 = bsl_r(v381, v376, v361);
																			(v359, v360, v361) = (v371, v383, v384);
																			continue 'l63;
																		} else {
																			break 'b71;
																		}
																	} else {
																		break 'b71;
																	}
																}
																v366 = bsl_r(v293, add_r(v278, sub_r(v360, v337)), v278);
																v367 = orr_r(v279, v293);
																(v331, v332) = (v367, v366);
																break 'b56;
															}
														}
													} else {
														(v331, v332) = (v279, v278);
														break 'b56;
													}
												}
												v333 = bic_r(v280, v331);
												v334 = any(&v333);
												if v334 {
													v387 = fla((fp as u64).wrapping_add(9728), 80);
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v333, 80);
													v389 = fla((fp as u64).wrapping_add(9792), 80);
													v390 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v391 = v390;
													v392 = bic_r(v333, v391);
													v393 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v395 = lda_u32(add64(v393, splat64(36u64 as u64)), v392);
													v396 = bsl_r(v392, v395, splat(0u32 as u32));
													(v399, v400, v401) = (v333, 0u32, splat(4294967295u32 as u32));
													'l64: loop {
														'b74: {
															v402 = any(&v399);
															if v402 {
																v406 = clt_r(splat(v400 as u32), v396);
																v409 = and_r(v406, ceq_r(v401, splat(4294967295u32 as u32)));
																v410 = and_r(v399, v409);
																v411 = any(&v410);
																if v411 {
																	v414 = i649d2490b33c610e(cx, fp.wrapping_add(9728), v410, v75, v400);
																	v416 = lda_u32(add64(v414, splat64(4u64 as u64)), v410);
																	v417 = ceq_r(v416, splat(2u32 as u32));
																	v418 = v417;
																	v419 = and_r(v410, v418);
																	v421 = lda_u32(add64(v414, splat64(0u64 as u64)), v419);
																	v422 = lda_u32(v238, v419);
																	v424 = and_r(v417, cge_r(v421, v422));
																	(v427, v428, v429) = (v410, 0u32, v424);
																	'l75: loop {
																		'b84: {
																			v430 = any(&v427);
																			if v430 {
																				v439 = lda_u32(v238, v427);
																				v442 = and_r(clt_r(splat(v428 as u32), v439), v429);
																				v443 = and_r(v427, v442);
																				v444 = any(&v443);
																				if v444 {
																					v447 = add64(v414, splat64(8u64 as u64));
																					v451 = lda_u16(add64(v447, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v443);
																					v452 = v451;
																					v454 = lda_u64(add64(a0, splat64(280u64 as u64)), v443);
																					v456 = (4u32.wrapping_mul(v428) as u64);
																					v461 = bsl_r(v443, ceq_r(v452, and_r((lo::<1, 2>(shr64(v454, (v456 as u32) % 64))), splat(15u32 as u32))), v429);
																					if v444 {
																						v464 = v428.wrapping_add(1u32);
																						(v427, v428, v429) = (v443, v464, v461);
																						continue 'l75;
																					} else {
																						v432 = v461;
																						break 'b84;
																					}
																				} else {
																					v432 = v429;
																					break 'b84;
																				}
																			} else {
																				v432 = v429;
																				break 'b84;
																			}
																		}
																		'b95: {
																			v434 = ceq_r(v432, R([vdupq_n_u32(0); 1]));
																			v435 = and_r(v410, v434);
																			v436 = bic_r(v410, v435);
																			v437 = any(&v436);
																			if v437 {
																				id928bafa5c02df19(cx, fp.wrapping_add(9728), v436, a0, v414);
																				v468 = lda_u32(v261, v436);
																				v469 = lda_u32(v263, v436);
																				v471 = bsl_r(v436, sub_r(v468, v469), v401);
																				v474 = v471;
																				break 'b95;
																			} else {
																				v474 = v401;
																				break 'b95;
																			}
																		}
																		if v411 {
																			v476 = v400.wrapping_add(1u32);
																			(v399, v400, v401) = (v410, v476, v474);
																			continue 'l64;
																		} else {
																			v404 = v474;
																			break 'b74;
																		}
																	}
																} else {
																	v404 = v401;
																	break 'b74;
																}
															} else {
																v404 = v401;
																break 'b74;
															}
														}
														if v334 {
															'b87: {
																v479 = ceq_r(v404, splat(4294967295u32 as u32));
																v480 = v479;
																v481 = and_r(v333, v480);
																v482 = lda_u32(v238, v481);
																v484 = and_r(v479, ceq_r(v482, splat(1u32 as u32)));
																v486 = and_r(v484, ne64(v113, splat64(0u64 as u64)));
																v489 = and_r(v486, cne_r(v114, splat(2u32 as u32)));
																v490 = and_r(v333, v489);
																v491 = any(&v490);
																if v491 {
																	v495 = lda_u64(add64(a0, splat64(280u64 as u64)), v490);
																	v499 = i5a70367540d01442(cx, fp.wrapping_add(9728), v490, v113, and_r((lo::<1, 2>(shr64(v495, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v501 = v499;
																	v503 = ne64(v501, splat64(0u64 as u64));
																	v504 = and_r(v490, v503);
																	v505 = any(&v504);
																	if v505 {
																		'b96: {
																			v518 = fla((fp as u64).wrapping_add(8192), 4);
																			v519 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(9728), v504, a0, 0u32);
																			v520 = fla((fp as u64).wrapping_add(8448), 4);
																			v521 = (l64(v501)[first(&v504) & 7] as u64);
																			v523 = eq64(v501, splat64(v521 as u64));
																			v524 = bic_r(v504, v523);
																			v525 = any(&v524);
																			if v525 {
																				ie2778f79736d38cb(cx, fp.wrapping_add(9728), v504, v501, v519);
																				v529 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v504, 8);
																				break 'b96;
																			} else {
																				ib23d17b0c272c56e(cx, fp.wrapping_add(9728), v504, v521, v519);
																				v533 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v504, 8);
																				break 'b96;
																			}
																		}
																		cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(8448), &v504, 8);
																		v537 = fla((fp as u64).wrapping_add(8320), 4);
																		v538 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																		v539 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																		v541 = bsl_r(v504, sub_r(v538, v539), v404);
																		v508 = v541;
																		break 'b87;
																	} else {
																		v508 = v404;
																		break 'b87;
																	}
																} else {
																	v508 = v404;
																	break 'b87;
																}
															}
															cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v333, 80);
															v510 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
															v511 = v510;
															v512 = bic_r(v333, v511);
															v513 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
															v515 = lda_u32(add64(v513, splat64(36u64 as u64)), v512);
															v516 = bsl_r(v512, v515, splat(0u32 as u32));
															(v543, v544, v545) = (v333, 0u32, v508);
															'l94: loop {
																'b103: {
																	v546 = any(&v543);
																	if v546 {
																		v556 = clt_r(splat(v544 as u32), v516);
																		v559 = and_r(v556, ceq_r(v545, splat(4294967295u32 as u32)));
																		v560 = and_r(v543, v559);
																		v561 = any(&v560);
																		if v561 {
																			v564 = i649d2490b33c610e(cx, fp.wrapping_add(9728), v560, v75, v544);
																			v566 = lda_u32(add64(v564, splat64(4u64 as u64)), v560);
																			v567 = ceq_r(v566, splat(0u32 as u32));
																			v568 = v567;
																			v569 = and_r(v560, v568);
																			v571 = lda_u32(add64(v564, splat64(0u64 as u64)), v569);
																			v572 = lda_u32(v238, v569);
																			v574 = and_r(v567, ceq_r(v571, v572));
																			(v577, v578, v579) = (v560, 0u32, v574);
																			'l104: loop {
																				'b109: {
																					v580 = any(&v577);
																					if v580 {
																						v589 = lda_u32(v238, v577);
																						v592 = and_r(clt_r(splat(v578 as u32), v589), v579);
																						v593 = and_r(v577, v592);
																						v594 = any(&v593);
																						if v594 {
																							v597 = add64(v564, splat64(8u64 as u64));
																							v601 = lda_u16(add64(v597, splat64(((2u32.wrapping_mul(v578) as u64)) as u64)), v593);
																							v602 = v601;
																							v604 = lda_u64(add64(a0, splat64(280u64 as u64)), v593);
																							v606 = (4u32.wrapping_mul(v578) as u64);
																							v611 = bsl_r(v593, ceq_r(v602, and_r((lo::<1, 2>(shr64(v604, (v606 as u32) % 64))), splat(15u32 as u32))), v579);
																							if v594 {
																								v614 = v578.wrapping_add(1u32);
																								(v577, v578, v579) = (v593, v614, v611);
																								continue 'l104;
																							} else {
																								v582 = v611;
																								break 'b109;
																							}
																						} else {
																							v582 = v579;
																							break 'b109;
																						}
																					} else {
																						v582 = v579;
																						break 'b109;
																					}
																				}
																				'b115: {
																					v584 = ceq_r(v582, R([vdupq_n_u32(0); 1]));
																					v585 = and_r(v560, v584);
																					v586 = bic_r(v560, v585);
																					v587 = any(&v586);
																					if v587 {
																						(v621, v622, v623) = (v586, 0u32, splat64(2611923443488327891u64 as u64));
																						'l114: loop {
																							'b122: {
																								v624 = any(&v621);
																								if v624 {
																									v631 = lda_u32(v238, v621);
																									v633 = clt_r(splat(v622 as u32), v631);
																									v634 = and_r(v621, v633);
																									v635 = any(&v634);
																									if v635 {
																										v638 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(9728), v634, a0, v622);
																										v640 = i11a3743c438184c4(cx, fp.wrapping_add(9728), v634, v111, 0u32, v623, v638);
																										v641 = bsl_w(v634, v640, v623);
																										if v635 {
																											v644 = v622.wrapping_add(1u32);
																											(v621, v622, v623) = (v634, v644, v641);
																											continue 'l114;
																										} else {
																											v626 = v641;
																											break 'b122;
																										}
																									} else {
																										v626 = v623;
																										break 'b122;
																									}
																								} else {
																									v626 = v623;
																									break 'b122;
																								}
																							}
																							v627 = if23ee77c1f628c2b(cx, fp.wrapping_add(9728), v586, v111, 0u32, v544, v626);
																							v629 = bsl_r(v586, (lo::<1, 2>(v627)), v545);
																							v619 = v629;
																							break 'b115;
																						}
																					} else {
																						v619 = v545;
																						break 'b115;
																					}
																				}
																				if v561 {
																					v647 = v544.wrapping_add(1u32);
																					(v543, v544, v545) = (v560, v647, v619);
																					continue 'l94;
																				} else {
																					v548 = v619;
																					break 'b103;
																				}
																			}
																		} else {
																			v548 = v545;
																			break 'b103;
																		}
																	} else {
																		v548 = v545;
																		break 'b103;
																	}
																}
																v550 = ceq_r(v548, splat(4294967295u32 as u32));
																v551 = bic_r(v333, v550);
																v554 = bsl_r(v333, add_r(v332, bsl_r(v551, v548, v120)), v332);
																(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v554);
																continue 'l3;
															}
														} else {
															(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v332);
															continue 'l3;
														}
													}
												} else {
													(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v332);
													continue 'l3;
												}
											}
										} else {
											(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v278);
											continue 'l3;
										}
									} else {
										(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v267);
										continue 'l3;
									}
								} else {
									(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v144);
									continue 'l3;
								}
							} else {
								(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v144);
								continue 'l3;
							}
						} else {
							(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v66);
							continue 'l3;
						}
					} else {
						v53 = v66;
						break 'b4;
					}
				} else {
					v53 = v66;
					break 'b4;
				}
			}
		} else {
			v51 = i3d8861f2129cbc30(cx, fp.wrapping_add(0), v11, v42);
			v53 = v51;
			break 'b4;
		}
	}
	return v53;
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5516f5da373cdcb5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((fp as u64).wrapping_add(6400), 376);
				v13 = fla((fp as u64).wrapping_add(37632), 376);
				v14 = fla((fp as u64).wrapping_add(49664), 376);
				if v10 {
					ie6bed36d1c06fbc8(cx, fp.wrapping_add(74240), v0, a0, splat(a1 as u32));
					v21 = fla((fp as u64).wrapping_add(92160), 376);
					cpyb((fp as u64).wrapping_add(49664), (fp as u64).wrapping_add(92160), &v0, 376);
					break 'b6;
				} else {
					i8c352619892a71d7(cx, fp.wrapping_add(74240), v0, v6, a1);
					v25 = (fp as u64).wrapping_add(92160);
					cpy(at((fp as u64).wrapping_add(49664), iota(0), 376), [(v25 as u64); 8], &v0, 376);
					break 'b6;
				}
			}
			cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v0, 376);
			v29 = fla((fp as u64).wrapping_add(37936), 376);
			stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 376)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(37912), 376);
			stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 376)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(37896), 376);
			stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 376)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(61952), 4);
			v38 = fla((fp as u64).wrapping_add(18432), 4);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(37632), &v0, 376);
			v41 = i85851599ef373591(cx, fp.wrapping_add(31232), v0, v12);
			v18 = v41;
			break 'b5;
		} else {
			v16 = i385d6b5942cb0cfc(cx, fp.wrapping_add(0), v0, v6, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5543787dacd67cfb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = i3da52405010071fc(cx, fp.wrapping_add(9216), v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `sk_group_steps`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i554b0cf06464045f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5: R<1>, a6: u32, a7: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v54: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v62: R<1>;
	let mut v74: bool;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v76: R<1>;
	let mut v117: R<1>;
	let mut v86: R<1>;
	let mut v77: R<2>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v90: R<2>;
	let mut v96: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v98: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v145: u32;
	let mut v112: R<2>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v21.0[r], v24.0[r]) }]);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = fla((fp as u64).wrapping_add(3072), 4);
					v32 = cne_r(v30, splat(0u32 as u32));
					v33 = v32;
					v34 = bic_r(v3, v33);
					v36 = bsl_r(v34, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v37 = fla((fp as u64).wrapping_add(3328), 4);
					ie84209216d57ebfa(cx, fp.wrapping_add(5120), v3, v36, a5, a6, a7);
					v39 = fla((fp as u64).wrapping_add(8704), 4);
					cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(8704), &v3, 8);
					v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v44 = cne_r(v42, splat(0u32 as u32));
					v45 = and_r(v3, v44);
					v46 = bic_r(v3, v44);
					v47 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v49 = bsl_r(v46, v19, sub_r(v47, splat(1u32 as u32)));
					v50 = fla((fp as u64).wrapping_add(3840), 8);
					v51 = and_r(v3, v33);
					v52 = any(&v51);
					if v52 {
						v59 = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 1]));
						(v71, v72, v73) = (v51, v59, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v74 = any(&v71);
								if v74 {
									v80 = ge64(v72, splat64(128u64 as u64));
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										v86 = bsl_r(v81, add_r(v73, splat(1u32 as u32)), v73);
										if v82 {
											v90 = bsl_w(v81, shr64(v72, (7u64 as u32) % 64), v72);
											(v71, v72, v73) = (v81, v90, v86);
											continue 'l7;
										} else {
											v76 = v86;
											break 'b15;
										}
									} else {
										v76 = v73;
										break 'b15;
									}
								} else {
									v76 = v73;
									break 'b15;
								}
							}
							v77 = cat_w(v30, R([vdupq_n_u32(0); 1]));
							(v93, v94, v95) = (v51, v77, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v96 = any(&v93);
									if v96 {
										v102 = ge64(v94, splat64(128u64 as u64));
										v103 = and_r(v93, v102);
										v104 = any(&v103);
										if v104 {
											v108 = bsl_r(v103, add_r(v95, splat(1u32 as u32)), v95);
											if v104 {
												v112 = bsl_w(v103, shr64(v94, (7u64 as u32) % 64), v94);
												(v93, v94, v95) = (v103, v112, v108);
												continue 'l19;
											} else {
												v98 = v108;
												break 'b27;
											}
										} else {
											v98 = v95;
											break 'b27;
										}
									} else {
										v98 = v95;
										break 'b27;
									}
								}
								v99 = add_r(v76, v98);
								v62 = v99;
								break 'b8;
							}
						}
					} else {
						v62 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v63 = bsl_r(v34, splat(0u32 as u32), v62);
					v64 = fla((fp as u64).wrapping_add(4096), 4);
					i75b5a0e5c2315c4b(cx, fp.wrapping_add(5120), v3, v63, a5, a6, a7);
					v66 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(8192), &v3, 8);
					v69 = (a2 != 0u64);
					if v69 {
						v117 = v32;
						break 'b16;
					} else {
						v117 = splat(if v69 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v118 = v117;
					v119 = and_r(v3, v118);
					v120 = any(&v119);
					if v120 {
						v122 = add_r(splat(a3 as u32), v20);
						v123 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v124 = add_r(v122, v123);
						v127 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v119, a2, v124, cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 1])));
						v129 = i8f3368ef287933d1(cx, fp.wrapping_add(5120), v119, a2, v127, cat_w(v30, R([vdupq_n_u32(0); 1])));
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v132 = fla((fp as u64).wrapping_add(3844), 8);
				v133 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v134 = add_r(v20, v133);
				v135 = fla((fp as u64).wrapping_add(3200), 4);
				v136 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v138 = cne_r(v136, splat(0u32 as u32));
				v139 = and_r(v3, v138);
				v140 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v142 = bsl_r(v139, sub_r(v140, splat(1u32 as u32)), v19);
				v143 = any(&v3);
				if v143 {
					v145 = v18.wrapping_add(a6);
					if v143 {
						if ((v145 < a1)) {
							(v18, v19, v20) = (v145, v142, v134);
							continue 'l3;
						} else {
							v54 = v134;
							break 'b4;
						}
					} else {
						v54 = v134;
						break 'b4;
					}
				} else {
					v54 = v134;
					break 'b4;
				}
			}
		} else {
			v54 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `state_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i555620647d4ffb3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v25: R<1>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v89: u64;
	let mut v67: R<2>;
	let mut v90: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0u64;
	v13 = 0u32;
	v14 = false;
	(v16, v17, v18, v19, v20, v21, v22) = (v1, a1, splat64(v12 as u64), splat(v13 as u32), splat(if v14 { u32::MAX } else { 0 }), splat(if v14 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v23 = any(&v16);
			if v23 {
				v29 = cne_r(v17, splat(4294967295u32 as u32));
				v30 = and_r(v16, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v34 = fla((fp as u64).wrapping_add(6912), 80);
						v35 = fla((fp as u64).wrapping_add(9472), 80);
						v36 = (l64(a0)[first(&v30) & 7] as u64);
						v38 = eq64(a0, splat64(v36 as u64));
						v39 = bic_r(v30, v38);
						v40 = any(&v39);
						if v40 {
							icf935a467d784e4e(cx, fp.wrapping_add(13312), v30, a0, v17);
							v44 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v30, 80);
							break 'b9;
						} else {
							i835d92126de305a2(cx, fp.wrapping_add(13312), v30, v36, v17);
							v48 = fla((fp as u64).wrapping_add(22016), 80);
							cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v30, 80);
							break 'b9;
						}
					}
					'b14: {
						cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(9472), &v30, 80);
						v53 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v57 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v58 = bsl_w(v30, v53, v18);
						v59 = bsl_r(v30, v55, v19);
						v60 = bsl_r(v30, v57, v20);
						v62 = ceq_r(v60, R([vdupq_n_u32(0); 1]));
						v63 = and_r(v30, v62);
						v64 = any(&v63);
						if v64 {
							'b15: {
								v66 = fla((fp as u64).wrapping_add(12032), 4);
								v89 = (fp as u64).wrapping_add(12032);
								v67 = fla((fp as u64).wrapping_add(12288), 4);
								v90 = (fp as u64).wrapping_add(12288);
								v68 = iec2028a093352911(cx, fp.wrapping_add(13312), v63, v34, a2, v89, v90);
								v69 = v68;
								v70 = and_r(v63, v69);
								v71 = any(&v70);
								if v71 {
									v79 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v80 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v81 = i70802c6ea2988ac5(cx, fp.wrapping_add(13312), v70, v58, v79, v80, a3, a4);
									v82 = bsl_r(v70, v81, v68);
									v85 = v82;
									break 'b15;
								} else {
									v85 = v68;
									break 'b15;
								}
							}
							v86 = bsl_r(v63, v85, v21);
							v87 = orr_r(v22, v63);
							(v74, v75) = (v87, v86);
							break 'b14;
						} else {
							(v74, v75) = (v22, v21);
							break 'b14;
						}
					}
					v76 = bic_r(v30, v74);
					v77 = bsl_r(v76, v59, v17);
					(v16, v17, v18, v19, v20, v21, v22) = (v76, v77, v58, v59, v60, v75, v74);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = bic_r(v1, v22);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55624f5f73792db5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = ie94dec17f6b7d845(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i557779d2f32c0531(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u32(v20, v1);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v1, v23);
			v25 = bic_r(v1, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((fp as u64).wrapping_add(8192), 376);
					v33 = lda_u32(v20, v25);
					v34 = fla((fp as u64).wrapping_add(40192), 376);
					v35 = fla((fp as u64).wrapping_add(52224), 376);
					v36 = (l64(a0)[first(&v25) & 7] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v25, v38);
					v40 = any(&v39);
					if v40 {
						ie6bed36d1c06fbc8(cx, fp.wrapping_add(76800), v25, a0, v33);
						v44 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					} else {
						i94f50d20b0a459f9(cx, fp.wrapping_add(76800), v25, v36, v33);
						v48 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v25, 376);
				v52 = fla((fp as u64).wrapping_add(40496), 376);
				stj_u32(v25, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
				v54 = fla((fp as u64).wrapping_add(40472), 376);
				stj_u64(v25, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
				v56 = fla((fp as u64).wrapping_add(40456), 376);
				stj_u64(v25, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
				v58 = fla((fp as u64).wrapping_add(40464), 376);
				stj_u64(v25, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
				v60 = fla((fp as u64).wrapping_add(64512), 4);
				v62 = fla((fp as u64).wrapping_add(20224), 4);
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(40192), &v25, 376);
				v65 = i85851599ef373591(cx, fp.wrapping_add(33280), v25, v32);
				(v67, v68, v69, v70) = (v25, v65, splat(4294967295u32 as u32), v24);
				'l9: loop {
					'b14: {
						v71 = any(&v67);
						if v71 {
							v79 = cne_r(v68, splat(4294967295u32 as u32));
							v80 = and_r(v67, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v84 = lda_u32(v20, v80);
									v85 = iaaef0555156b2dbf(cx, fp.wrapping_add(33280), v80, a0, v84, v68, splat(2u32 as u32));
									v86 = eq64(v85, a3);
									v87 = v86;
									v88 = and_r(v80, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lda_u32(v20, v88);
										v93 = iaaef0555156b2dbf(cx, fp.wrapping_add(33280), v88, a0, v92, v68, splat(3u32 as u32));
										v95 = bsl_r(v88, eq64(v93, a4), v86);
										v98 = v95;
										break 'b17;
									} else {
										v98 = v86;
										break 'b17;
									}
								}
								'b20: {
									v99 = v98;
									v100 = and_r(v80, v99);
									v101 = any(&v100);
									if v101 {
										v103 = lda_u32(v20, v100);
										v104 = iaaef0555156b2dbf(cx, fp.wrapping_add(33280), v100, a0, v103, v68, splat(4u32 as u32));
										v106 = bsl_r(v100, eq64(v104, a5), v98);
										v109 = v106;
										break 'b20;
									} else {
										v109 = v98;
										break 'b20;
									}
								}
								'b23: {
									v110 = v109;
									v111 = and_r(v80, v110);
									v112 = any(&v111);
									if v112 {
										v114 = lda_u32(v20, v111);
										v115 = iaaef0555156b2dbf(cx, fp.wrapping_add(33280), v111, a0, v114, v68, splat(5u32 as u32));
										v117 = bsl_r(v111, (lo::<1, 2>(v115)), v69);
										v118 = orr_r(v70, v111);
										(v121, v122) = (v118, v117);
										break 'b23;
									} else {
										(v121, v122) = (v70, v69);
										break 'b23;
									}
								}
								v123 = bic_r(v80, v121);
								v124 = any(&v123);
								if v124 {
									v126 = i85851599ef373591(cx, fp.wrapping_add(33280), v123, v32);
									(v67, v68, v69, v70) = (v123, v126, v122, v121);
									continue 'l9;
								} else {
									(v73, v74) = (v121, v122);
									break 'b14;
								}
							} else {
								(v73, v74) = (v70, v69);
								break 'b14;
							}
						} else {
							(v73, v74) = (v70, v69);
							break 'b14;
						}
					}
					v75 = bic_r(v25, v73);
					v76 = bsl_r(v75, splat(4294967295u32 as u32), v74);
					v30 = v76;
					break 'b5;
				}
			} else {
				v30 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i14beeb8802a1dfad(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `order_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i559103ab9bacb588(cx: Cx) {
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
	i830c7ab05d18daff(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i559385f7c280c47f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> bool {
	let mut v10: R<1>;
	let mut v16: R<1>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v59: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v81: bool;
	let mut v84: bool;
	let mut v61: u32;
	let mut v65: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v94: bool;
	let mut v119: u8;
	let mut v120: u32;
	let mut v121: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v239: u32;
	let mut v237: u32;
	let mut v98: u8;
	let mut v99: u32;
	let mut v101: u64;
	let mut v107: bool;
	let mut v110: bool;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v154: bool;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: bool;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v259: u32;
	let mut v261: bool;
	let mut v264: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v266: u64;
	let mut v270: u16;
	let mut v271: u32;
	let mut v272: u32;
	let mut v274: bool;
	let mut v277: bool;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v190: i64;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v203: bool;
	let mut v278: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v301: bool;
	let mut v221: R<1>;
	let mut v222: u32;
	let mut v223: R<2>;
	let mut v225: i64;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v307: bool;
	let mut v310: bool;
	let mut v302: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v328: bool;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v282: bool;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v283: u64;
	let mut v287: u16;
	let mut v288: u32;
	let mut v290: u64;
	let mut v297: bool;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v453: u32;
	let mut v342: i64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v348: u32;
	let mut v351: i64;
	let mut v354: i32;
	let mut v362: u64;
	let mut v366: u32;
	let mut v314: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u32;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v317: bool;
	let mut v378: bool;
	let mut v320: bool;
	let mut v323: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v389: R<1>;
	let mut v391: u64;
	let mut v393: u32;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: R<2>;
	let mut v402: i64;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v429: R<1>;
	let mut v431: u64;
	let mut v433: u32;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: u32;
	let mut v440: R<2>;
	let mut v442: i64;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v419: bool;
	let mut v420: R<1>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v38 = false;
		v40 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v48 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v49 = (((a1 as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(352u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		if ((v51 == 4294967295u32)) {
			v59 = false;
			break 'b3;
		} else {
			'b6: {
				v56 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v57 = (0u32 < v56);
				if v57 {
					v68 = (0u32 < v40);
					v71 = v68;
					break 'b6;
				} else {
					v71 = v57;
					break 'b6;
				}
			}
			'b9: {
				if v71 {
					v74 = (((v42.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v75 = (v74 as u32);
					v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v81 = (v75 == ((((v77.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v84 = v81;
					break 'b9;
				} else {
					v84 = v71;
					break 'b9;
				}
			}
			'b13: {
				if v84 {
					v61 = 0u32;
					'l12: loop {
						v62 = v61.wrapping_add(1u32);
						v63 = any(&v10);
						if v63 {
							'b23: {
								v88 = (v62 < v56);
								if v88 {
									v91 = (v62 < v40);
									v94 = v91;
									break 'b23;
								} else {
									v94 = v88;
									break 'b23;
								}
							}
							'b32: {
								if v94 {
									v98 = (((v42.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
									v99 = (v98 as u32);
									v101 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v107 = (v99 == ((((v101.wrapping_shr(((4u32.wrapping_mul(v62) as u64)) as u32) as u32)) & 15u32)));
									v110 = v107;
									break 'b32;
								} else {
									v110 = v94;
									break 'b32;
								}
							}
							if v110 {
								v61 = v62;
								continue 'l12;
							} else {
								v65 = v62;
								break 'b13;
							}
						} else {
							v65 = v62;
							break 'b13;
						}
					}
				} else {
					v65 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v65 == v56)) {
					if ((v56 < v40)) {
						v119 = (((v42.wrapping_add(((v56 as u64))) as u64)) as *const u8).read_unaligned();
						v120 = (v119 as u32);
						v121 = (((v50 as u64)) as *const u32).read_unaligned();
						if ((v120 == v121)) {
							(v128, v129, v130) = (v10, splat(v44 as u32), splat(v46 as u32));
							'l30: loop {
								'b41: {
									v131 = any(&v128);
									if v131 {
										v134 = clt_r(v129, v130);
										v135 = and_r(v128, v134);
										v136 = any(&v135);
										if v136 {
											v140 = R([{ let r = 0usize; vshlq_u32(add_r(v129, v130).0[r], vdupq_n_s32(-1)) }]);
											v141 = i4710580829d1829c(cx, fp.wrapping_add(6144), v135, a0, a1, v140, splat(v56 as u32));
											v143 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v141.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v144 = and_r(v135, v143);
											v145 = bic_r(v135, v143);
											v147 = bsl_r(v144, add_r(v140, splat(1u32 as u32)), v129);
											v148 = bsl_r(v145, v140, v130);
											(v128, v129, v130) = (v135, v147, v148);
											continue 'l30;
										} else {
											(v151, v152, v153) = (v10, v129, splat(v46 as u32));
											break 'b41;
										}
									} else {
										(v151, v152, v153) = (v10, v129, splat(v46 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v154 = any(&v151);
										if v154 {
											v157 = clt_r(v152, v153);
											v158 = and_r(v151, v157);
											v159 = any(&v158);
											if v159 {
												v163 = R([{ let r = 0usize; vshlq_u32(add_r(v152, v153).0[r], vdupq_n_s32(-1)) }]);
												v164 = i4710580829d1829c(cx, fp.wrapping_add(6144), v158, a0, a1, v163, splat(v56 as u32));
												v166 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v164.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v167 = and_r(v158, v166);
												v168 = bic_r(v158, v166);
												v170 = bsl_r(v167, add_r(v163, splat(1u32 as u32)), v152);
												v171 = bsl_r(v168, v163, v153);
												(v151, v152, v153) = (v158, v170, v171);
												continue 'l41;
											} else {
												(v174, v175, v176) = (v10, v129, v152);
												break 'b50;
											}
										} else {
											(v174, v175, v176) = (v10, v129, v152);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v177 = any(&v174);
											if v177 {
												v180 = clt_r(v175, v176);
												v181 = and_r(v174, v180);
												v182 = any(&v181);
												if v182 {
													v186 = R([{ let r = 0usize; vshlq_u32(add_r(v175, v176).0[r], vdupq_n_s32(-1)) }]);
													v187 = (((v50 as u64)) as *const u32).read_unaligned();
													v188 = ib1e8ccc332db42dd(cx, fp.wrapping_add(6144), v181, a1, v186, splat(v187 as u32));
													v190 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v192 = lt64s(v188, splat64(v190 as u64));
													v193 = and_r(v181, v192);
													v194 = bic_r(v181, v192);
													v196 = bsl_r(v193, add_r(v186, splat(1u32 as u32)), v175);
													v197 = bsl_r(v194, v186, v176);
													(v174, v175, v176) = (v181, v196, v197);
													continue 'l50;
												} else {
													(v200, v201, v202) = (v10, v175, v152);
													break 'b58;
												}
											} else {
												(v200, v201, v202) = (v10, v175, v152);
												break 'b58;
											}
										}
										'l58: loop {
											'b66: {
												v203 = any(&v200);
												if v203 {
													v215 = clt_r(v201, v202);
													v216 = and_r(v200, v215);
													v217 = any(&v216);
													if v217 {
														v221 = R([{ let r = 0usize; vshlq_u32(add_r(v201, v202).0[r], vdupq_n_s32(-1)) }]);
														v222 = (((v50 as u64)) as *const u32).read_unaligned();
														v223 = ib1e8ccc332db42dd(cx, fp.wrapping_add(6144), v216, a1, v221, splat(v222 as u32));
														v225 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
														v227 = ge64s(splat64(v225 as u64), v223);
														v228 = and_r(v216, v227);
														v229 = bic_r(v216, v227);
														v231 = bsl_r(v228, add_r(v221, splat(1u32 as u32)), v201);
														v232 = bsl_r(v229, v221, v202);
														(v200, v201, v202) = (v216, v231, v232);
														continue 'l58;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
											(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v56);
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v175)[last(&v10)] as u32));
											(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v201)[last(&v10)] as u32));
											v59 = true;
											break 'b3;
										}
									}
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				if v48 {
					v239 = 0u32;
					break 'b31;
				} else {
					v237 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v239 = v237;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v239)) {
					(v242, v243, v244, v245) = (v10, 0u32, v16, v38);
					'l42: loop {
						'b51: {
							v246 = i5a998ee151fdff86(cx, fp.wrapping_add(6144), v242, a1, v243);
							v248 = (((base_on(&v242, (v246.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v249 = (v248 == 2u32);
							if v249 {
								v259 = (((base_on(&v242, (v246.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v261 = if any(&v242) { ((v259 > v56)) } else { v249 };
								v264 = v261;
								break 'b51;
							} else {
								v264 = v249;
								break 'b51;
							}
						}
						'b59: {
							if v264 {
								v266 = v246.wrapping_add(8u64);
								v270 = (((base_on(&v242, (v266.wrapping_add(((2u32.wrapping_mul(v56) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v271 = (v270 as u32);
								v272 = (((base_on(&v242, (v50 as u64)) as u64)) as *const u32).read_unaligned();
								v274 = if any(&v242) { ((v271 == v272)) } else { v264 };
								v277 = v274;
								break 'b59;
							} else {
								v277 = v264;
								break 'b59;
							}
						}
						'b69: {
							v278 = any(&v242);
							if v278 {
								'b70: {
									if v57 {
										v307 = if any(&v242) { v277 } else { v57 };
										v310 = v307;
										break 'b70;
									} else {
										v310 = v57;
										break 'b70;
									}
								}
								if v310 {
									(v280, v281, v282) = (v242, 0u32, v277);
									'l78: loop {
										v283 = v246.wrapping_add(8u64);
										v287 = (((base_on(&v280, (v283.wrapping_add(((2u32.wrapping_mul(v281) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v288 = (v287 as u32);
										v290 = (((base_on(&v280, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v297 = if any(&v280) { ((v288 == ((((v290.wrapping_shr(((4u32.wrapping_mul(v281) as u64)) as u32) as u32)) & 15u32)))) } else { v282 };
										v298 = bic_r(v280, v244);
										v299 = any(&v298);
										if v299 {
											v314 = v281.wrapping_add(1u32);
											if v299 {
												'b97: {
													v317 = (v314 < v56);
													if v317 {
														v320 = if any(&v298) { v297 } else { v317 };
														v323 = v320;
														break 'b97;
													} else {
														v323 = v317;
														break 'b97;
													}
												}
												if v323 {
													(v280, v281, v282) = (v298, v314, v297);
													continue 'l78;
												} else {
													v301 = v297;
													break 'b69;
												}
											} else {
												v301 = v297;
												break 'b69;
											}
										} else {
											v301 = v297;
											break 'b69;
										}
									}
								} else {
									v301 = v277;
									break 'b69;
								}
							} else {
								v301 = v277;
								break 'b69;
							}
						}
						'b75: {
							v302 = bic_r(v242, v244);
							if ((!v301)) {
								(v330, v331) = (v244, v245);
								break 'b75;
							} else {
								v328 = any(&v302);
								if v328 {
									'b87: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v56 != 0u32)) {
											i4502c1c9caa17ba7(cx, fp.wrapping_add(6144), v302, a0, splat64(v246 as u64));
											break 'b87;
										} else {
											v342 = (v246 as i64);
											v346 = (v342.wrapping_sub(((v49 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v347 = a0.wrapping_add(340u64);
											v348 = v346.wrapping_add(40u32);
											v351 = (((v348 & ((!3u32)))) as i64);
											v354 = (((v49.wrapping_add(((v348 as u64))) as u64)) as *const i32).read_unaligned();
											(((v347 as u64)) as *mut u32).write_unaligned(((v351.wrapping_add((((v354 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v362 = a0.wrapping_add(332u64);
											v366 = (((v49.wrapping_add(((v348.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v362 as u64)) as *mut u32).write_unaligned(v366);
											break 'b87;
										}
									}
									v369 = a0.wrapping_add(328u64);
									v370 = (((v369 as u64)) as *const u32).read_unaligned();
									v371 = a0.wrapping_add(332u64);
									v372 = (((v371 as u64)) as *const u32).read_unaligned();
									v373 = (((v371 as u64)) as *const u32).read_unaligned();
									(v375, v376, v377) = (v302, splat(v370 as u32), splat(v372 as u32));
									'l92: loop {
										'b100: {
											v378 = any(&v375);
											if v378 {
												v383 = clt_r(v376, v377);
												v384 = and_r(v375, v383);
												v385 = any(&v384);
												if v385 {
													v389 = R([{ let r = 0usize; vshlq_u32(add_r(v376, v377).0[r], vdupq_n_s32(-1)) }]);
													v391 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v393 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v395 = add_r(splat(v393 as u32), mul_r(splat(4u32 as u32), v389));
													v398 = ld_u32((0u64.wrapping_add((v391 as u64))) as *const u8, ix_on(v384, v395), 1);
													v399 = (((v50 as u64)) as *const u32).read_unaligned();
													v400 = ibe226fcfcf4d0489(cx, fp.wrapping_add(6144), v384, a1, v398, v399);
													v402 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v404 = lt64s(v400, splat64(v402 as u64));
													v405 = and_r(v384, v404);
													v406 = bic_r(v384, v404);
													v408 = bsl_r(v405, add_r(v389, splat(1u32 as u32)), v376);
													v409 = bsl_r(v406, v389, v377);
													v410 = bic_r(v384, v244);
													(v375, v376, v377) = (v410, v408, v409);
													continue 'l92;
												} else {
													break 'b100;
												}
											} else {
												break 'b100;
											}
										}
										(((v369 as u64)) as *mut u32).write_unaligned((words1(v376)[last(&v302)] as u32));
										(v413, v414, v415) = (v302, v376, splat(v373 as u32));
										'l103: loop {
											'b108: {
												v416 = any(&v413);
												if v416 {
													v423 = clt_r(v414, v415);
													v424 = and_r(v413, v423);
													v425 = any(&v424);
													if v425 {
														v429 = R([{ let r = 0usize; vshlq_u32(add_r(v414, v415).0[r], vdupq_n_s32(-1)) }]);
														v431 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v433 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v435 = add_r(splat(v433 as u32), mul_r(splat(4u32 as u32), v429));
														v438 = ld_u32((0u64.wrapping_add((v431 as u64))) as *const u8, ix_on(v424, v435), 1);
														v439 = (((v50 as u64)) as *const u32).read_unaligned();
														v440 = ibe226fcfcf4d0489(cx, fp.wrapping_add(6144), v424, a1, v438, v439);
														v442 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
														v444 = ge64s(splat64(v442 as u64), v440);
														v445 = and_r(v424, v444);
														v446 = bic_r(v424, v444);
														v448 = bsl_r(v445, add_r(v429, splat(1u32 as u32)), v414);
														v449 = bsl_r(v446, v429, v415);
														v450 = bic_r(v424, v244);
														(v413, v414, v415) = (v450, v448, v449);
														continue 'l103;
													} else {
														break 'b108;
													}
												} else {
													break 'b108;
												}
											}
											(((v371 as u64)) as *mut u32).write_unaligned((words1(v414)[last(&v302)] as u32));
											v419 = if any(&v302) { true } else { v245 };
											v420 = orr_r(v244, v302);
											(v330, v331) = (v420, v419);
											break 'b75;
										}
									}
								} else {
									(v330, v331) = (v244, v245);
									break 'b75;
								}
							}
						}
						v332 = bic_r(v242, v330);
						v333 = any(&v332);
						if v333 {
							v453 = v243.wrapping_add(1u32);
							if v333 {
								if ((v453 < v239)) {
									(v242, v243, v244, v245) = (v332, v453, v330, v331);
									continue 'l42;
								} else {
									(v251, v252) = (v330, v331);
									break 'b43;
								}
							} else {
								(v251, v252) = (v330, v331);
								break 'b43;
							}
						} else {
							(v251, v252) = (v330, v331);
							break 'b43;
						}
					}
				} else {
					(v251, v252) = (v16, v38);
					break 'b43;
				}
			}
			v253 = bic_r(v10, v251);
			v254 = if any(&v253) { false } else { v252 };
			v59 = v254;
			break 'b3;
		}
	}
	return v59;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i561167024501c943(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	v0 = k;
	v18 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = i92b8d03997bc1749(cx, fp.wrapping_add(10752), v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, splat(v21 as u32));
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5690d59ca43e676e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]);
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-7)) }]);
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v63; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v72; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v79; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	return ;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56c0a27a3cce04a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i6da0d4610b72ce94(cx, fp.wrapping_add(4096), v16, splat64(a0 as u64), a1, splat64(a2 as u64), 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56e6b7d20e7cd422(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v74: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = add64(a0, splat64(180u64 as u64));
			v20 = lda_u32(v19, v2);
			v22 = ceq_r(v20, splat(4294967295u32 as u32));
			v23 = and_r(v2, v22);
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				'b8: {
					v31 = fla((fp as u64).wrapping_add(8960), 376);
					v32 = lda_u32(v19, v24);
					v33 = fla((fp as u64).wrapping_add(41216), 376);
					v34 = fla((fp as u64).wrapping_add(53248), 376);
					v35 = (l64(a0)[first(&v24) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v24, v37);
					v39 = any(&v38);
					if v39 {
						ie6bed36d1c06fbc8(cx, fp.wrapping_add(77824), v24, a0, v32);
						v43 = fla((fp as u64).wrapping_add(95744), 376);
						cpyb((fp as u64).wrapping_add(53248), (fp as u64).wrapping_add(95744), &v24, 376);
						break 'b8;
					} else {
						i94f50d20b0a459f9(cx, fp.wrapping_add(77824), v24, v35, v32);
						v47 = fla((fp as u64).wrapping_add(95744), 376);
						cpyb((fp as u64).wrapping_add(53248), (fp as u64).wrapping_add(95744), &v24, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(41216), (fp as u64).wrapping_add(53248), &v24, 376);
				v51 = fla((fp as u64).wrapping_add(41520), 376);
				stj_u32(v24, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41520)).wrapping_add(j as u64 * 376)) as *mut u8);
				v53 = fla((fp as u64).wrapping_add(41496), 376);
				stj_u64(v24, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(41496)).wrapping_add(j as u64 * 376)) as *mut u8);
				v55 = fla((fp as u64).wrapping_add(41480), 376);
				stj_u64(v24, a1, |j| (((fp as u64).wrapping_add(41480)).wrapping_add(j as u64 * 376)) as *mut u8);
				v57 = fla((fp as u64).wrapping_add(41488), 376);
				stj_u64(v24, a2, |j| (((fp as u64).wrapping_add(41488)).wrapping_add(j as u64 * 376)) as *mut u8);
				v59 = fla((fp as u64).wrapping_add(65536), 4);
				v61 = fla((fp as u64).wrapping_add(20992), 4);
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(41216), &v24, 376);
				v64 = i85851599ef373591(cx, fp.wrapping_add(34304), v24, v31);
				(v66, v67, v68, v69, v70) = (v24, v64, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				'l9: loop {
					'b14: {
						v71 = any(&v66);
						if v71 {
							v77 = cne_r(v67, splat(4294967295u32 as u32));
							v78 = and_r(v66, v77);
							v79 = any(&v78);
							if v79 {
								'b17: {
									v82 = lda_u32(v19, v78);
									v83 = iaaef0555156b2dbf(cx, fp.wrapping_add(34304), v78, a0, v82, v67, splat(2u32 as u32));
									v84 = lda_u32(v19, v78);
									v85 = iaaef0555156b2dbf(cx, fp.wrapping_add(34304), v78, a0, v84, v67, splat(3u32 as u32));
									v86 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
									v87 = v86;
									v88 = and_r(v78, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lt64s(a4, v83);
										v93 = eq64(a4, v83);
										v98 = bsl_r(v88, ceq_r(orr_r(v92, and_r(v93, lt64s(a5, v85))), R([vdupq_n_u32(0); 1])), v86);
										v101 = v98;
										break 'b17;
									} else {
										v101 = v86;
										break 'b17;
									}
								}
								'b22: {
									v102 = v101;
									v103 = and_r(v78, v102);
									v104 = bic_r(v78, v103);
									v105 = bic_r(v104, v23);
									v106 = any(&v105);
									if v106 {
										'b23: {
											v108 = ceq_r(v68, splat(4294967295u32 as u32));
											v109 = v108;
											v110 = bic_r(v105, v109);
											v111 = any(&v110);
											if v111 {
												v120 = lt64s(v83, v69);
												v121 = eq64(v83, v69);
												v125 = bsl_r(v110, orr_r(v120, and_r(v121, lt64s(v85, v70))), v108);
												v128 = v125;
												break 'b23;
											} else {
												v128 = v108;
												break 'b23;
											}
										}
										v129 = v128;
										v130 = and_r(v105, v129);
										v131 = bsl_r(v130, v67, v68);
										v132 = bsl_w(v130, v83, v69);
										v133 = bsl_w(v130, v85, v70);
										(v114, v115, v116) = (v131, v132, v133);
										break 'b22;
									} else {
										(v114, v115, v116) = (v68, v69, v70);
										break 'b22;
									}
								}
								v117 = bic_r(v78, v23);
								v118 = any(&v117);
								if v118 {
									v135 = i85851599ef373591(cx, fp.wrapping_add(34304), v117, v31);
									(v66, v67, v68, v69, v70) = (v117, v135, v114, v115, v116);
									continue 'l9;
								} else {
									v73 = v114;
									break 'b14;
								}
							} else {
								v73 = v68;
								break 'b14;
							}
						} else {
							v73 = v68;
							break 'b14;
						}
					}
					v74 = bsl_r(v24, v73, splat(4294967295u32 as u32));
					v29 = v74;
					break 'b5;
				}
			} else {
				v29 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v27 = ie3066a61ed8bf170(cx, fp.wrapping_add(0), v2, v13, a1, a2, a3, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

