//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia03a855349800b66(cx: Cx) {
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
	i7ef100a36c209fc4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `pl_fold`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia055c3bf1f698946(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v43: R<1>;
	let mut v45: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v113: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v168: R<2>;
	let mut v269: bool;
	let mut v184: bool;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v186: R<1>;
	let mut v264: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v306: R<1>;
	let mut v215: R<2>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v255: R<2>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v328: R<1>;
	let mut v228: R<1>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v329: bool;
	let mut v350: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v414: R<1>;
	let mut v355: bool;
	let mut v416: R<1>;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v363: R<1>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v357: R<1>;
	let mut v446: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v448: R<2>;
	let mut v449: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v477: u32;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v391: R<1>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: bool;
	let mut v538: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v403: R<1>;
	let mut v555: R<1>;
	v10 = k;
	v43 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v45 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v47 = add_r(splat(v45 as u32), mul_r(splat(4u32 as u32), a4));
	v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v47), 1);
	v51 = add_r(v43, splat(416u32 as u32));
	v53 = add64(splat64(a3 as u64), cat_w(v51, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v51); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v55 = add_r(v50, splat(16u32 as u32));
	v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v55), 1);
	v59 = add_r(v50, splat(20u32 as u32));
	v62 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v59), 1);
	v63 = add_r(v50, splat(36u32 as u32));
	v66 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v63), 1);
	v67 = add_r(v50, splat(24u32 as u32));
	v70 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v67), 1);
	v71 = ceq_r(v62, splat(0u32 as u32));
	v72 = v71;
	v73 = bic_r(v10, v72);
	v76 = add_r(add_r(splat(2624u32 as u32), mul_r(splat(16u32 as u32), v66)), splat(12u32 as u32));
	v79 = ld_u32(base_on(&v73, 0u64.wrapping_add((a1 as u64))), ix_on(v73, v76), 1);
	v82 = orr_r(v71, cne_r(v79, splat(0u32 as u32)));
	v83 = and_r(v10, v82);
	v84 = bic_r(v10, v83);
	v85 = any(&v84);
	if v85 {
		v87 = fla((cx.fp as u64).wrapping_add(9472), 64);
		v88 = fla((cx.fp as u64).wrapping_add(11520), 64);
		if2833326c810d58d(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v84, a0, a1, a2, a3, a4, v50);
		v90 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(28672), &v84, 64);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(11520), &v84, 64);
		v93 = add_r(v43, splat(424u32 as u32));
		v94 = add_r(v93, splat(0u32 as u32));
		v97 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v84, v94), 1);
		v99 = ne64(cat_w(v97, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
		v100 = add_r(v93, splat(4u32 as u32));
		v103 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v84, v100), 1);
		v104 = add_r(v50, splat(48u32 as u32));
		(v107, v108, v109, v110) = (v84, splat(0u32 as u32), splat64(0u64 as u64), v104);
		'l3: loop {
			'b8: {
				v111 = any(&v107);
				if v111 {
					v115 = clt_r(v108, v70);
					v116 = clt_r(v108, splat(64u32 as u32));
					v118 = and_r(v115, v116);
					v119 = and_r(v107, v118);
					v120 = any(&v119);
					if v120 {
						'b13: {
							v123 = v116;
							v124 = and_r(v119, v123);
							v125 = bic_r(v119, v123);
							v126 = mul_r(splat(4u32 as u32), v108);
							v127 = add_r(v93, v126);
							v130 = ld_u32(base_on(&v124, 0u64.wrapping_add((a3 as u64))), ix_on(v124, v127), 1);
							v132 = bsl_w(v125, splat64(0u64 as u64), cat_w(v130, R([vdupq_n_u32(0); 1])));
							v134 = add_r(add_r(v43, splat(680u32 as u32)), v126);
							v137 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v119, v134), 1);
							v138 = cat_w(v137, R([vdupq_n_u32(0); 1]));
							v140 = lt64(splat64(0u64 as u64), v132);
							v141 = and_r(v119, v140);
							v142 = any(&v141);
							if v142 {
								v145 = add64(v132, v138);
								v147 = v109;
								v148 = add64(v147, v145);
								v150 = lt64(v148, v147);
								v151 = bic_r(v141, v150);
								v153 = bsl_w(v141, bsl_w(v151, v148, splat64(18446744073709551615u64 as u64)), v109);
								v154 = add_r(v110, splat(16u32 as u32));
								v157 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v154), 1);
								v159 = sx64(v157);
								v160 = add_r(v110, splat(20u32 as u32));
								v163 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v160), 1);
								v165 = sx64(v163);
								(v181, v182, v183) = (v141, splat(0u32 as u32), splat(4294967295u32 as u32));
								'l12: loop {
									'b25: {
										v184 = any(&v181);
										if v184 {
											v193 = fla((cx.fp as u64).wrapping_add(9524), 64);
											v194 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 64);
											v195 = clt_r(v182, v194);
											v198 = and_r(v195, ceq_r(v183, splat(4294967295u32 as u32)));
											v199 = and_r(v181, v198);
											v200 = any(&v199);
											if v200 {
												'b35: {
													v203 = fla((cx.fp as u64).wrapping_add(9496), 64);
													v204 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 64);
													v205 = fla((cx.fp as u64).wrapping_add(9504), 64);
													v206 = ld_u64(((cx.fp as u64).wrapping_add(9504)) as *const u8, iota(0), 64);
													v207 = ic9da46f07de99ffc(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v199, a0, v204, v206, v182);
													v208 = ibd57bf154af6778e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v199, a0, v207);
													v209 = eq64(v208, v159);
													v210 = v209;
													v211 = and_r(v199, v210);
													v212 = any(&v211);
													if v212 {
														v215 = i5c15224620eab1ec(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v211, a0, v207);
														v217 = bsl_r(v211, eq64(v215, v165), v209);
														v220 = v217;
														break 'b35;
													} else {
														v220 = v209;
														break 'b35;
													}
												}
												v221 = v220;
												v222 = and_r(v199, v221);
												v223 = bsl_r(v222, v182, v183);
												v224 = bic_r(v199, v83);
												v225 = any(&v224);
												if v225 {
													v228 = bsl_r(v224, add_r(v182, splat(1u32 as u32)), v182);
													(v181, v182, v183) = (v224, v228, v223);
													continue 'l12;
												} else {
													v186 = v223;
													break 'b25;
												}
											} else {
												v186 = v183;
												break 'b25;
											}
										} else {
											v186 = v183;
											break 'b25;
										}
									}
									v187 = bic_r(v141, v83);
									v189 = cne_r(v186, splat(4294967295u32 as u32));
									v190 = and_r(v187, v189);
									v191 = any(&v190);
									if v191 {
										v231 = add_r(v43, splat(936u32 as u32));
										v233 = add_r(v231, mul_r(splat(8u32 as u32), v186));
										v235 = add64(splat64(a3 as u64), cat_w(v233, R([vdupq_n_u32(0); 1])));
										v236 = add_r(v108, splat(1u32 as u32));
										v238 = clt_r(v236, splat(64u32 as u32));
										v239 = and_r(v190, v238);
										v240 = bic_r(v190, v238);
										v242 = add_r(v93, mul_r(splat(4u32 as u32), v236));
										v245 = ld_u32(base_on(&v239, 0u64.wrapping_add((a3 as u64))), ix_on(v239, v242), 1);
										v248 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v190, bsl_w(v240, splat64(0u64 as u64), cat_w(v245, R([vdupq_n_u32(0); 1]))), 65536u64);
										{ let i = words1(v233); stj_u64(v190, bsl_w(v190, { let w0 = l64(v248); let w1 = l64(v132); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v251 = add_r(v43, splat(1448u32 as u32));
										v253 = add_r(v251, mul_r(splat(4u32 as u32), v186));
										v255 = add64(splat64(a3 as u64), cat_w(v253, R([vdupq_n_u32(0); 1])));
										v256 = add_r(v110, splat(28u32 as u32));
										v259 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v190, v256), 1);
										{ let i = words1(v253); stj_u32(v190, v259, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v168 = v153;
										break 'b13;
									} else {
										v168 = v153;
										break 'b13;
									}
								}
							} else {
								v168 = v109;
								break 'b13;
							}
						}
						v169 = add_r(v110, splat(8u32 as u32));
						v172 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v169), 1);
						v177 = bsl_r(v119, add_r(v110, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v172)))), v110);
						v178 = bic_r(v119, v83);
						v179 = any(&v178);
						if v179 {
							v264 = bsl_r(v178, add_r(v108, splat(1u32 as u32)), v108);
							(v107, v108, v109, v110) = (v178, v264, v168, v177);
							continue 'l3;
						} else {
							v113 = v168;
							break 'b8;
						}
					} else {
						v113 = v109;
						break 'b8;
					}
				} else {
					v113 = v109;
					break 'b8;
				}
			}
			(v267, v268) = (v84, splat(0u32 as u32));
			'l11: loop {
				'b22: {
					v269 = any(&v267);
					if v269 {
						v276 = clt_r(v268, add_r(v70, splat(1u32 as u32)));
						v279 = and_r(v276, clt_r(v268, splat(64u32 as u32)));
						v280 = and_r(v267, v279);
						v281 = any(&v280);
						if v281 {
							v284 = mul_r(splat(4u32 as u32), v268);
							v285 = add_r(v93, v284);
							{ let i = words1(v285); stj_u32(v280, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v290 = add_r(add_r(v43, splat(680u32 as u32)), v284);
							{ let i = words1(v290); stj_u32(v280, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v294 = bic_r(v280, v83);
							v295 = any(&v294);
							if v295 {
								v299 = bsl_r(v294, add_r(v268, splat(1u32 as u32)), v268);
								(v267, v268) = (v294, v299);
								continue 'l11;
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
				'b34: {
					v271 = v99;
					v272 = and_r(v84, v271);
					v273 = any(&v272);
					if v273 {
						v302 = add_r(v43, splat(420u32 as u32));
						{ let i = words1(v302); stj_u32(v272, v103, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v306 = add_r(v43, splat(408u32 as u32));
						{ let i = words1(v306); stj_u64(v272, v113, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b34;
					} else {
						break 'b34;
					}
				}
				'b42: {
					v312 = add_r(v43, splat(16u32 as u32));
					v315 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v84, v312), 1);
					v317 = ceq_r(v315, splat(0u32 as u32));
					v318 = and_r(v84, v317);
					v319 = bic_r(v84, v317);
					v320 = any(&v318);
					if v320 {
						'b43: {
							v323 = cne_r(v58, splat(4294967295u32 as u32));
							v324 = and_r(v318, v323);
							v325 = any(&v324);
							if v325 {
								v331 = fla((cx.fp as u64).wrapping_add(15360), 4);
								v332 = fla((cx.fp as u64).wrapping_add(15616), 4);
								v333 = icf298840404b56da(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v324, splat64(a0 as u64), v87, v58, v331, v332);
								v334 = cne_r(v333, splat(4294967295u32 as u32));
								v335 = v334;
								v336 = and_r(v324, v335);
								v337 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(8 * r))));
								v339 = and_r(v334, cne_r(v337, splat(4294967295u32 as u32)));
								v340 = v339;
								v341 = and_r(v324, v340);
								v342 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(8 * r))));
								v343 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
								v346 = bsl_r(v324, and_r(v339, cne_r(v342, v343)), splat(if false { u32::MAX } else { 0 }));
								v349 = v346;
								break 'b43;
							} else {
								v349 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						v350 = fla((cx.fp as u64).wrapping_add(15360), 4);
						{ let i = words1(iota(0)); stj_u32(v318, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v353, v354) = (v318, v349);
						'l46: loop {
							'b57: {
								v355 = any(&v353);
								if v355 {
									v363 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
									v364 = fla((cx.fp as u64).wrapping_add(9524), 64);
									v365 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 64);
									v366 = clt_r(v363, v365);
									v369 = and_r(v366, ceq_r(v354, R([vdupq_n_u32(0); 1])));
									v370 = and_r(v353, v369);
									v371 = any(&v370);
									if v371 {
										'b65: {
											v374 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
											v375 = cne_r(v374, v58);
											v376 = v375;
											v377 = and_r(v370, v376);
											v378 = any(&v377);
											if v378 {
												v381 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
												v382 = iae88ecaab9b7c2a1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v377, splat64(a0 as u64), v87, v381);
												v383 = bsl_r(v377, v382, v375);
												v386 = v383;
												break 'b65;
											} else {
												v386 = v375;
												break 'b65;
											}
										}
										'b77: {
											v387 = v386;
											v388 = and_r(v370, v387);
											v389 = any(&v388);
											if v389 {
												v391 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
												v392 = (((cx.fp as u64).wrapping_add(15360).wrapping_add(first(&v388) as u64 * 4)) as *const u32).read_unaligned();
												v393 = i287e5ff48bf536fb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v388, splat64(a0 as u64), v87, v392);
												v395 = bsl_r(v388, lt64(splat64(0u64 as u64), v393), v386);
												v398 = v395;
												break 'b77;
											} else {
												v398 = v386;
												break 'b77;
											}
										}
										v399 = bsl_r(v370, v398, v354);
										v400 = bic_r(v370, v83);
										v401 = any(&v400);
										if v401 {
											v403 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
											{ let i = words1(iota(0)); stj_u32(v400, add_r(v403, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											(v353, v354) = (v400, v399);
											continue 'l46;
										} else {
											v357 = v399;
											break 'b57;
										}
									} else {
										v357 = v354;
										break 'b57;
									}
								} else {
									v357 = v354;
									break 'b57;
								}
							}
							v358 = bic_r(v318, v83);
							v359 = v357;
							v360 = and_r(v358, v359);
							v361 = bsl_r(v360, splat(1u32 as u32), splat(0u32 as u32));
							v328 = v361;
							break 'b42;
						}
					} else {
						v328 = splat(0u32 as u32);
						break 'b42;
					}
				}
				'b49: {
					v329 = any(&v319);
					if v329 {
						v409 = cne_r(v315, splat(4u32 as u32));
						v410 = and_r(v319, v409);
						v411 = any(&v410);
						if v411 {
							v416 = add_r(v43, splat(408u32 as u32));
							v419 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v410, v416), 1);
							v420 = add_r(v43, splat(0u32 as u32));
							v423 = ld_u64((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v410, v420), 1);
							v424 = v423;
							v425 = add_r(v43, splat(420u32 as u32));
							v428 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v410, v425), 1);
							v429 = cat_w(v428, R([vdupq_n_u32(0); 1]));
							v430 = v424;
							v432 = lt64(splat64(1u64 as u64), v429);
							v433 = bic_r(v410, v432);
							v435 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v410, v430, bsl_w(v433, splat64(1u64 as u64), v429));
							v437 = lt64(splat64(1u64 as u64), v419);
							v438 = bic_r(v410, v437);
							v439 = bsl_w(v438, splat64(1u64 as u64), v419);
							(v442, v443, v444, v445) = (v410, splat(0u32 as u32), v439, splat(if false { u32::MAX } else { 0 }));
							'l52: loop {
								'b64: {
									v446 = any(&v442);
									if v446 {
										v453 = fla((cx.fp as u64).wrapping_add(9524), 64);
										v454 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 64);
										v456 = clt_r(v443, v454);
										v457 = and_r(v442, v456);
										v458 = any(&v457);
										if v458 {
											'b74: {
												v461 = iae88ecaab9b7c2a1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v457, splat64(a0 as u64), v87, v443);
												v463 = ceq_r(v461, R([vdupq_n_u32(0); 1]));
												v464 = and_r(v457, v463);
												v465 = bic_r(v457, v464);
												v466 = bic_r(v465, v83);
												v467 = any(&v466);
												if v467 {
													'b78: {
														v470 = add_r(v43, splat(152u32 as u32));
														v472 = add_r(v470, mul_r(splat(4u32 as u32), v443));
														v475 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v466, v472), 1);
														v476 = cat_w(v475, R([vdupq_n_u32(0); 1]));
														v477 = (words1(v443)[first(&v466) & 7] as u32);
														v478 = i287e5ff48bf536fb(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v466, splat64(a0 as u64), v87, v477);
														v479 = lt64(splat64(0u64 as u64), v476);
														v482 = and_r(v479, lt64(v476, v478));
														v483 = and_r(v466, v482);
														v484 = any(&v483);
														if v484 {
															v492 = iedf4e02cad6827a3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v483, v444, v478);
															v494 = bsl_w(v483, bsl_w(v483, { let w0 = l64(v492); let w1 = l64(v476); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v444);
															v497 = v494;
															break 'b78;
														} else {
															v497 = v444;
															break 'b78;
														}
													}
													v498 = eq64(v419, splat64(0u64 as u64));
													v499 = v498;
													v500 = and_r(v466, v499);
													v502 = add_r(add_r(v43, splat(88u32 as u32)), v443);
													v505 = ld_u8(base_on(&v500, 0u64.wrapping_add((a3 as u64))), ix_on(v500, v502), 1);
													v508 = and_r(v498, cne_r(v505, splat(0u32 as u32)));
													v509 = v508;
													v510 = and_r(v466, v509);
													v512 = lt64(splat64(1u64 as u64), v476);
													v513 = bic_r(v510, v512);
													v518 = and_r(v508, ge64(v478, mul64(splat64(2u64 as u64), bsl_w(v513, splat64(1u64 as u64), v476))));
													v519 = and_r(v466, v518);
													v520 = bsl_r(v519, splat(if true { u32::MAX } else { 0 }), v445);
													(v487, v488) = (v497, v520);
													break 'b74;
												} else {
													(v487, v488) = (v444, v445);
													break 'b74;
												}
											}
											v489 = bic_r(v457, v83);
											v490 = any(&v489);
											if v490 {
												v523 = bsl_r(v489, add_r(v443, splat(1u32 as u32)), v443);
												(v442, v443, v444, v445) = (v489, v523, v487, v488);
												continue 'l52;
											} else {
												(v448, v449) = (v487, v488);
												break 'b64;
											}
										} else {
											(v448, v449) = (v444, v445);
											break 'b64;
										}
									} else {
										(v448, v449) = (v444, v445);
										break 'b64;
									}
								}
								v450 = bic_r(v410, v83);
								v451 = any(&v450);
								if v451 {
									'b83: {
										v526 = and_r(v450, v271);
										v527 = any(&v526);
										if v527 {
											'b86: {
												v530 = lt64(v435, splat64(250u64 as u64));
												v532 = and_r(v530, ge64(v419, splat64(250u64 as u64)));
												v533 = v532;
												v534 = bic_r(v526, v533);
												v535 = any(&v534);
												if v535 {
													v549 = i40def9c6e6698b67(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v534, 8u64, v435);
													v551 = bsl_r(v534, lt64(v549, v419), v532);
													v554 = v551;
													break 'b86;
												} else {
													v554 = v532;
													break 'b86;
												}
											}
											v555 = bsl_r(v526, v554, v99);
											v538 = v555;
											break 'b83;
										} else {
											v538 = v99;
											break 'b83;
										}
									}
									v539 = v538;
									v540 = and_r(v450, v539);
									v541 = bic_r(v450, v539);
									v542 = bsl_r(v540, splat(2u32 as u32), v328);
									v545 = orr_r(ge64(v448, splat64(250u64 as u64)), v449);
									v546 = and_r(v541, v545);
									v547 = bsl_r(v546, splat(1u32 as u32), v542);
									v414 = v547;
									break 'b49;
								} else {
									v414 = v328;
									break 'b49;
								}
							}
						} else {
							v414 = v328;
							break 'b49;
						}
					} else {
						v414 = v328;
						break 'b49;
					}
				}
				if v85 {
					{ let i = words1(v51); stj_u32(v84, v414, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `consolidate_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia05f72c02c60734d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v102: R<1>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: u32;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v116: R<1>;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(8704);
	v51 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, a29);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v76 = a29.wrapping_sub(v60);
			v78 = ceq_r(a30, splat(0u32 as u32));
			v79 = and_r(v6, v78);
			v80 = any(&v79);
			if v80 {
				'b8: {
					v82 = a27.wrapping_add(0u64);
					v87 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v88 = (v76 >= v87);
					if v88 {
						v102 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v99 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								v115 = splat(if v100 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v111 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v113 = bsl_r(v79, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
								v115 = v113;
								break 'b13;
							}
						}
						v116 = bsl_r(v79, v115, splat(if v88 { u32::MAX } else { 0 }));
						v102 = v116;
						break 'b8;
					}
				}
				v103 = v102;
				v104 = bic_r(v79, v103);
				v106 = (words1(bsl_r(v104, splat(0u32 as u32), splat(1u32 as u32)))[first(&v79) & 7] as u32);
				(((v82 as u64)) as *mut u32).write_unaligned(v106);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v93 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v94 = (v93 != 0u32);
		if v94 {
			return ;
		} else {
			v119 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v120 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v64, v67, true);
			v122 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v6, 216);
			v125 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v126 = v64.wrapping_add(4u64);
			v127 = (((v126 as u64)) as *const u32).read_unaligned();
			v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v127);
			v129 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v130 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v131 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v128, v130);
			v133 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v6, 64);
			v136 = (((v126 as u64)) as *const u32).read_unaligned();
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v50, v136);
			i6bf4e5aa191a7bee(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v119, v125, splat64(v137 as u64), v76, a30, a31, a27);
			return ;
		}
	}
}

/// `layer_kept`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0740f8d9a8d5ac8(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: i64;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	'b5: {
		v5 = k;
		v16 = (l64(a0)[first(&v5) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v5, v18);
		v20 = (l64(a2)[first(&v5) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v5, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v5) & 7] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v5, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v33 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v5), R([vdupq_n_u32(0); 1]));
			v34 = v33;
			v35 = and_r(v5, v34);
			v36 = bic_r(v5, v35);
			v37 = any(&v36);
			if v37 {
				v43 = lda_u64(a0, v36);
				v45 = lda_u32(add64(v43, splat64(220u64 as u64)), v36);
				v46 = ceq_r(v45, splat(0u32 as u32));
				v51 = orr_r(v46, cgt_r(splat(8u32.wrapping_mul(a1.wrapping_add(1u32)) as u32), v45));
				v52 = and_r(v36, v51);
				v53 = orr_r(v35, v52);
				v54 = bic_r(v36, v53);
				v55 = any(&v54);
				if v55 {
					v58 = lda_u64(a0, v54);
					v59 = (!0u32);
					v61 = (((216u32 & v59)) as i64);
					v63 = lda_u32(add64(v58, splat64(216u64 as u64)), v54);
					v67 = lo::<1, 2>(add64(splat64(v61 as u64), mul64(sx64(v63), splat64((1i64 as i64) as u64))));
					v69 = add_r(v67, splat(8u32.wrapping_mul(a1) as u32));
					v70 = lda_u64(a0, v54);
					v74 = lda_u32(add64(v70, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v54);
					v76 = ceq_r(v74, splat(0u32 as u32));
					v77 = and_r(v54, v76);
					v78 = orr_r(v53, v77);
					v79 = bic_r(v54, v78);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(a0, v79);
						v85 = cat_w(and_r(v69, splat(v59 as u32)), R([vdupq_n_u32(0); 1]));
						v88 = lda_u32(add64(v83, cat_w(v69, R([vdupq_n_u32(0); 1]))), v79);
						sta_u32(a2, v79, (lo::<1, 2>(add64(v85, mul64(sx64(v88), splat64((1i64 as i64) as u64))))));
						v94 = lda_u32(a2, v79);
						sta_u32(a3, v79, add_r(v94, v74));
						v97 = bsl_r(v79, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v41 = v97;
						break 'b5;
					} else {
						v41 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v41 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v41 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v39 = i4248f5729dd17b85(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v16, a1, v20, v25);
			v41 = splat(if v39 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0c2a5aafc5f2c84(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u32;
	let mut v56: u32;
	let mut v60: u64;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u32;
	let mut v123: u32;
	v4 = k;
	v42 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (cx.fp as u64).wrapping_add(7936);
	v47 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v49 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v49 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	core::ptr::copy((v47 as u64) as *const u8, (v46 as u64) as *mut u8, 176);
	v52 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v52 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v56 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v52);
			v60 = a1.wrapping_add((((v52.wrapping_mul(v42) as u64)).wrapping_mul(4u64)));
			v63 = a2.wrapping_add(((v52.wrapping_mul(v44) as u64)));
			v69 = ((v52.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v74 = add_r(splat(a27.wrapping_sub(v56).wrapping_mul(8u32) as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v4, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v105 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v106 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i4004cd0d4c19d82f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v60, v63);
			v108 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v93, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v93, 144);
			v112 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v113 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v46, v112);
			v114 = fla((cx.fp as u64).wrapping_add(20096), 144);
			v115 = ld_u32(((cx.fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
			v116 = ic3472fd33ad5fce3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v117 = iebe255271f967c1c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105);
			v118 = fla((cx.fp as u64).wrapping_add(20076), 144);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
			v120 = (((cx.fp as u64).wrapping_add(20096).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			v121 = (words1(v116)[first(&v93) & 7] as u32);
			v122 = (words1(v117)[first(&v93) & 7] as u32);
			v123 = (((cx.fp as u64).wrapping_add(20076).wrapping_add(first(&v93) as u64 * 144)) as *const u32).read_unaligned();
			if1c6a64ba46c7e55(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v93, v105, v113, v120, v113, v121, v122, v123, v74);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_xany`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0fd9c104191269e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v23 = add_r(a1, splat(4u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v23), 1);
		v27 = i73dc7f157f8ff9a4(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v16, v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v42 = (((v20.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(v22).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v44 = if3bbe4634f368aeb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v31, a0, v27, a2, ((v42 as i32)));
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = and_r(v31, v46);
			v48 = orr_r(v30, v47);
			v49 = bic_r(v31, v48);
			v50 = any(&v49);
			if v50 {
				v55 = fla((cx.fp as u64).wrapping_add(10240), 368);
				v56 = fla((cx.fp as u64).wrapping_add(22016), 368);
				ifd1affbf6739c015(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v49, a0, a1, v27, v44);
				v58 = fla((cx.fp as u64).wrapping_add(69632), 368);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(69632), &v49, 368);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22016), &v49, 368);
				v61 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v49, v55);
				(v64, v65, v66, v67) = (v49, v61, splat(if false { u32::MAX } else { 0 }), v48);
				'l6: loop {
					'b11: {
						v68 = any(&v64);
						if v68 {
							v76 = cne_r(v65, splat(4294967295u32 as u32));
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = ib466152a1f6ed672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v77, a0, a1, v27, v44, v65);
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v66);
								v85 = orr_r(v67, v83);
								v86 = bic_r(v77, v85);
								v87 = any(&v86);
								if v87 {
									v90 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v86, v55);
									v91 = bsl_r(v86, v90, v65);
									(v64, v65, v66, v67) = (v86, v91, v84, v85);
									continue 'l6;
								} else {
									(v70, v71) = (v85, v84);
									break 'b11;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					}
					v72 = bic_r(v49, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v53 = v73;
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v53;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia131652866cad4db(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	v1 = k;
	v10 = i7b0799f45714a1dc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i4fe43e6d8ebc1b10(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = id7a326498bfd38b6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia15b495243c990a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v124: u64;
	let mut v126: u32;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: R<1>;
	let mut v183: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(54272);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 176);
				v112 = fla((cx.fp as u64).wrapping_add(25600), 176);
				ida194bdcd038da8e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, v52, v66, v69);
				v114 = fla((cx.fp as u64).wrapping_add(50176), 176);
				cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(50176), &v99, 176);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(25600), &v99, 176);
				v117 = (cx.fp as u64).wrapping_add(31232);
				v119 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, v52, v119);
				v121 = (cx.fp as u64).wrapping_add(37632);
				core::ptr::write_bytes((v121 as u64) as *mut u8, 0, 16);
				(((v121 as u64)) as *mut u64).write_unaligned(v120);
				v124 = (cx.fp as u64).wrapping_add(37640);
				v126 = (((v120.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v124 as u64)) as *mut u32).write_unaligned(v126);
				v128 = (cx.fp as u64).wrapping_add(38400);
				core::ptr::copy((v121 as u64) as *const u8, (v128 as u64) as *mut u8, 16);
				v130 = (cx.fp as u64).wrapping_add(31744);
				core::ptr::copy((v128 as u64) as *const u8, (v130 as u64) as *mut u8, 16);
				core::ptr::copy((v130 as u64) as *const u8, (v117 as u64) as *mut u8, 16);
				v133 = fla((cx.fp as u64).wrapping_add(32256), 56);
				v134 = fla((cx.fp as u64).wrapping_add(34048), 56);
				i1989b08e4233e00f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, v111, v80);
				v136 = fla((cx.fp as u64).wrapping_add(40960), 56);
				cpyb((cx.fp as u64).wrapping_add(34048), (cx.fp as u64).wrapping_add(40960), &v99, 56);
				cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(34048), &v99, 56);
				v139 = fla((cx.fp as u64).wrapping_add(32304), 56);
				v140 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32304)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v141 = v140;
				v142 = and_r(v99, v141);
				v143 = any(&v142);
				if v143 {
					v146 = i1549bea00cef61bf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v142, v133);
					v147 = i150b2b54ec85362d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v142, splat64(v117 as u64), v133, v146);
					v148 = bsl_r(v142, v147, splat(0u32 as u32));
					v150 = ceq_r(v148, splat(4294967295u32 as u32));
					v151 = and_r(v142, v150);
					v152 = fla((cx.fp as u64).wrapping_add(32305), 56);
					v153 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32305)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v154 = v153;
					v155 = bic_r(v151, v154);
					v157 = bsl_r(v151, bsl_r(v155, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v148);
					v160 = v157;
					break 'b13;
				} else {
					v160 = splat(0u32 as u32);
					break 'b13;
				}
			}
			'b16: {
				v161 = fla((cx.fp as u64).wrapping_add(32306), 56);
				v162 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(32306)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
				v163 = v162;
				v164 = and_r(v99, v163);
				v165 = any(&v164);
				if v165 {
					v167 = add64(v133, splat64(24u64 as u64));
					v168 = i1549bea00cef61bf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v164, v167);
					v169 = i150b2b54ec85362d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v164, splat64(v117 as u64), v167, v168);
					v170 = bsl_r(v164, v169, splat(0u32 as u32));
					v172 = ceq_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v164, v172);
					v174 = bsl_r(v173, splat(4294967295u32 as u32), v170);
					v177 = v174;
					break 'b16;
				} else {
					v177 = splat(0u32 as u32);
					break 'b16;
				}
			}
			v179 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, v52, v179);
			v182 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v80));
			v183 = cat_w(v182, R([vdupq_n_u32(0); 1]));
			{ let i = words1(v182); stj_u32(v99, v160, |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			{ let i = words1(v182); stj_u32(v99, v177, |j| ((0u64.wrapping_add(4u64).wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia17eb8960551eeb9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v58: u32;
	let mut v65: u64;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v158: u64;
	let mut v160: u32;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v234: u64;
	let mut v238: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v142: R<1>;
	let mut v243: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v655: u64;
	let mut v656: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v321: R<2>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v339: R<1>;
	let mut v356: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v419: R<1>;
	let mut v421: R<2>;
	let mut v422: R<1>;
	let mut v426: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v392: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v464: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v495: bool;
	let mut v481: R<1>;
	let mut v483: u32;
	let mut v484: R<2>;
	let mut v486: u32;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v497: R<1>;
	let mut v589: u32;
	let mut v590: u32;
	let mut v591: u32;
	let mut v592: u32;
	let mut v593: R<1>;
	let mut v594: u32;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v498: u64;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: u32;
	let mut v504: R<1>;
	let mut v505: R<2>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v523: u64;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v565: bool;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v620: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v573: u64;
	let mut v575: R<1>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v586: R<1>;
	v14 = k;
	v58 = 0u32;
	v65 = 0u64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v14, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v119 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v145 = fla((cx.fp as u64).wrapping_add(20992), 176);
			v146 = fla((cx.fp as u64).wrapping_add(26624), 176);
			ida194bdcd038da8e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v90, v93);
			v148 = fla((cx.fp as u64).wrapping_add(59392), 176);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(59392), &v14, 176);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26624), &v14, 176);
			v151 = (cx.fp as u64).wrapping_add(32256);
			v153 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v154 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v153);
			v155 = (cx.fp as u64).wrapping_add(46848);
			core::ptr::write_bytes((v155 as u64) as *mut u8, 0, 16);
			(((v155 as u64)) as *mut u64).write_unaligned(v154);
			v158 = (cx.fp as u64).wrapping_add(46856);
			v160 = (((v154.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v158 as u64)) as *mut u32).write_unaligned(v160);
			v162 = (cx.fp as u64).wrapping_add(47616);
			core::ptr::copy((v155 as u64) as *const u8, (v162 as u64) as *mut u8, 16);
			v164 = (cx.fp as u64).wrapping_add(32768);
			core::ptr::copy((v162 as u64) as *const u8, (v164 as u64) as *mut u8, 16);
			core::ptr::copy((v164 as u64) as *const u8, (v151 as u64) as *mut u8, 16);
			v168 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v168);
			v171 = (((v90.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v172 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v76, v171);
			v173 = fla((cx.fp as u64).wrapping_add(21016), 176);
			v174 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v176 = lda_u32(add64(v174, splat64(332u64 as u64)), v14);
			v179 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v180 = fla((cx.fp as u64).wrapping_add(34304), 24);
			v181 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v182 = sub_r(v176, splat(1u32 as u32));
			v183 = fla((cx.fp as u64).wrapping_add(35072), 24);
			v184 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 176)) as *const u64).read_unaligned();
			ib1fcfb6f1104df15(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v184, v182);
			v186 = fla((cx.fp as u64).wrapping_add(49152), 24);
			cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(49152), &v14, 24);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35072), &v14, 24);
			v189 = i1549bea00cef61bf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, v180);
			v190 = i150b2b54ec85362d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v14, splat64(v151 as u64), v180, v189);
			v192 = ceq_r(v190, splat(4294967295u32 as u32));
			v193 = bic_r(v14, v192);
			v194 = bsl_r(v193, splat(0u32 as u32), v176);
			v195 = add_r(v194, splat(2u32 as u32));
			v197 = add_r(v195, mul_r(splat(2u32 as u32), v179));
			v198 = fla((cx.fp as u64).wrapping_add(46592), 16);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v14, 16);
			v200 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v201 = fla((cx.fp as u64).wrapping_add(46600), 16);
			v202 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v206 = lda_u32(add64(v200, cat_w(add_r(v202, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v14, 16);
			v208 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v209 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v213 = lda_u32(add64(v208, cat_w(add_r(v209, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v14, 16);
			v215 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v216 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v220 = lda_u32(add64(v215, cat_w(add_r(v216, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v14, 16);
			v222 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
			v223 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
			v227 = lda_u32(add64(v222, cat_w(add_r(v223, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			v230 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v227, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v234 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v238 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v240, v241, v242) = (v14, splat(0u32 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v243 = any(&v240);
					if v243 {
						v247 = clt_r(v241, v197);
						v248 = and_r(v240, v247);
						v249 = any(&v248);
						if v249 {
							'b24: {
								v252 = (words1(v241)[first(&v248) & 7] as u32);
								v253 = i4c28b93c904a2a8c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v145, v169, v194, v197, v252, v238, a30, a31, a27);
								v256 = bsl_r(v248, splat(((v253.wrapping_shr(32u64 as u32) as u32)) as u32), v241);
								v259 = clt_r(a30, splat(((v253 as u32)) as u32));
								v260 = and_r(v248, v259);
								v261 = bic_r(v248, v259);
								v263 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v265 = ld_u32(base_on(&v260, 0u64.wrapping_add((v238 as u64))), ix_on(v260, a30), 4);
								v266 = bsl_r(v261, splat(4294967295u32 as u32), v265);
								v267 = fla((cx.fp as u64).wrapping_add(38680), 32);
								{ let i = words1(iota(0)); stj_u8(v248, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38680)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v269 = fla((cx.fp as u64).wrapping_add(38681), 32);
								{ let i = words1(iota(0)); stj_u8(v248, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38681)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v271 = fla((cx.fp as u64).wrapping_add(38684), 32);
								{ let i = words1(iota(0)); stj_u32(v248, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38684)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v274 = cne_r(v266, splat(4294967295u32 as u32));
								v275 = and_r(v248, v274);
								v276 = any(&v275);
								if v276 {
									v279 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v280 = fla((cx.fp as u64).wrapping_add(39680), 32);
									i717fb85e7d73948c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v275, v145, v169, v172, v194, v266);
									v282 = fla((cx.fp as u64).wrapping_add(54272), 32);
									cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(54272), &v275, 32);
									cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(39680), &v275, 32);
									break 'b24;
								} else {
									break 'b24;
								}
							}
							'b27: {
								v287 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v288 = v287;
								v289 = and_r(v248, v288);
								v290 = bic_r(v248, v288);
								v291 = any(&v289);
								if v291 {
									v293 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v294 = i1549bea00cef61bf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v289, v293);
									v297 = v294;
									break 'b27;
								} else {
									v297 = splat64(v65 as u64);
									break 'b27;
								}
							}
							'b30: {
								v298 = bsl_w(v290, splat64(0u64 as u64), v297);
								v299 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
								v300 = v299;
								v301 = and_r(v248, v300);
								v302 = bic_r(v248, v300);
								v303 = any(&v301);
								if v303 {
									v305 = fla((cx.fp as u64).wrapping_add(38656), 32);
									v306 = i150b2b54ec85362d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v301, splat64(v151 as u64), v305, v298);
									v309 = v306;
									break 'b30;
								} else {
									v309 = splat(v58 as u32);
									break 'b30;
								}
							}
							v310 = bsl_r(v302, splat(4294967295u32 as u32), v309);
							v311 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v312 = v311;
							v313 = and_r(v248, v312);
							v314 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38681)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
							v315 = and_r(v311, v314);
							v316 = ceq_r(v310, splat(4294967295u32 as u32));
							v317 = and_r(v315, v316);
							v318 = mul_r(splat(2u32 as u32), a30);
							v321 = add64(splat64(a28 as u64), mul64(cat_w(v318, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v322 = v317;
							v323 = bic_r(v248, v322);
							{ let i = words1(v318); stj_u32(v248, bsl_r(v323, splat(4294967295u32 as u32), v266), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v326 = add_r(v318, splat(1u32 as u32));
							v329 = add64(splat64(a28 as u64), mul64(cat_w(v326, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v330 = lo::<1, 2>(v298);
							{ let i = words1(v326); stj_u32(v248, v330, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v334, v335, v336) = (v248, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v337 = any(&v334);
									if v337 {
										v348 = and_r(v317, clt_r(v335, a30));
										v351 = and_r(v348, ceq_r(v336, splat(4294967295u32 as u32)));
										v352 = and_r(v334, v351);
										v353 = any(&v352);
										if v353 {
											'b41: {
												v356 = mul_r(splat(2u32 as u32), v335);
												v359 = add64(splat64(a28 as u64), mul64(cat_w(v356, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v360 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v352, v356), 4);
												v361 = cne_r(v360, splat(4294967295u32 as u32));
												v362 = v361;
												v363 = and_r(v352, v362);
												v364 = add_r(v356, splat(1u32 as u32));
												v368 = ld_u32(base_on(&v363, 0u64.wrapping_add((a28 as u64))), ix_on(v363, v364), 4);
												v370 = and_r(v361, ceq_r(v368, v330));
												v371 = v370;
												v372 = and_r(v352, v371);
												v373 = any(&v372);
												if v373 {
													v376 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v372, v356), 4);
													v377 = fla((cx.fp as u64).wrapping_add(41984), 32);
													i717fb85e7d73948c(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v372, v145, v169, v172, v194, v376);
													v379 = fla((cx.fp as u64).wrapping_add(54272), 32);
													cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(54272), &v372, 32);
													v381 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v382 = i05b2b1d993950aa2(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v372, v377, v381);
													v383 = bsl_r(v372, v382, v370);
													v386 = v383;
													break 'b41;
												} else {
													v386 = v370;
													break 'b41;
												}
											}
											v387 = v386;
											v388 = and_r(v352, v387);
											v389 = bsl_r(v388, v335, v336);
											if v353 {
												v392 = bsl_r(v352, add_r(v335, splat(1u32 as u32)), v335);
												(v334, v335, v336) = (v352, v392, v389);
												continue 'l31;
											} else {
												v339 = v389;
												break 'b36;
											}
										} else {
											v339 = v336;
											break 'b36;
										}
									} else {
										v339 = v336;
										break 'b36;
									}
								}
								'b42: {
									v341 = and_r(v317, ceq_r(v339, splat(4294967295u32 as u32)));
									v342 = v341;
									v343 = and_r(v248, v342);
									v344 = bic_r(v248, v342);
									v345 = any(&v343);
									if v345 {
										v395 = fla((cx.fp as u64).wrapping_add(38656), 32);
										v396 = ib5150624f1f389cc(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v343, v395);
										v399 = v396;
										break 'b42;
									} else {
										v399 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b48: {
									v400 = bsl_r(v344, splat(0u32 as u32), v399);
									v401 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v402 = bsl_r(v344, splat(0u32 as u32), splat(1u32 as u32));
									v403 = fla((cx.fp as u64).wrapping_add(42496), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v402, a30, a31, a27);
									v405 = fla((cx.fp as u64).wrapping_add(49664), 8);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49664), &v248, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v248, 8);
									v408 = fla((cx.fp as u64).wrapping_add(42752), 8);
									v409 = fla((cx.fp as u64).wrapping_add(43008), 8);
									icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, v400, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(43008), (cx.fp as u64).wrapping_add(49664), &v248, 8);
									cpyb((cx.fp as u64).wrapping_add(42752), (cx.fp as u64).wrapping_add(43008), &v248, 8);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v248, 16);
									v414 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v415 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v419 = lda_u32(add64(v414, cat_w(add_r(v415, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v248, 16);
									v421 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v422 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v426 = lda_u32(add64(v421, cat_w(add_r(v422, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v248, 16);
									v428 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
									v429 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
									v433 = lda_u32(add64(v428, cat_w(add_r(v429, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v248);
									v434 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v437 = and_r(v341, clt_r(add_r(v419, v434), v213));
									v438 = v437;
									v439 = and_r(v248, v438);
									v440 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v444 = and_r(v437, cle_r(add_r(add_r(v426, v440), v400), v220));
									v445 = v444;
									v446 = and_r(v248, v445);
									v447 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v451 = and_r(v444, clt_r(add_r(v433, v447), v230));
									v452 = and_r(v248, v451);
									v453 = any(&v452);
									if v453 {
										cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v452, 16);
										v456 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
										v457 = add_r(v456, splat(88u32 as u32));
										v460 = and_r(v457, splat(((!0u32)) as u32));
										v461 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
										v464 = lda_u32(add64(v461, cat_w(v457, R([vdupq_n_u32(0); 1]))), v452);
										v468 = add_r(add_r(v460, mul_r(v464, splat((1i64 as i32) as u32))), v426);
										v469 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v470 = add_r(v468, v469);
										v471 = fla((cx.fp as u64).wrapping_add(44800), 4);
										v472 = fla((cx.fp as u64).wrapping_add(38664), 32);
										v473 = ld_u32(((cx.fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										{ let i = words1(iota(0)); stj_u32(v452, v473, |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v492, v493, v494) = (v452, v242, v470);
										'l47: loop {
											'b55: {
												v495 = any(&v492);
												if v495 {
													v548 = fla((cx.fp as u64).wrapping_add(38656), 32);
													v549 = fla((cx.fp as u64).wrapping_add(45056), 4);
													v550 = i7cd21c528e97d4b0(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, v548, v471, v549);
													v551 = bsl_r(v492, v550, v493);
													v552 = cne_r(v550, splat(0u32 as u32));
													v555 = and_r(v552, cne_r(v551, splat(4294967295u32 as u32)));
													v556 = and_r(v492, v555);
													v557 = any(&v556);
													if v557 {
														(v562, v563, v564) = (v556, splat(0u32 as u32), v494);
														'l57: loop {
															v565 = any(&v562);
															if v565 {
																v568 = clt_r(v563, v551);
																v569 = and_r(v562, v568);
																v570 = any(&v569);
																if v570 {
																	v573 = (((v151 as u64)) as *const u64).read_unaligned();
																	v575 = bsl_r(v569, add_r(v564, splat(1u32 as u32)), v564);
																	v577 = add64(splat64(v573 as u64), cat_w(v564, R([vdupq_n_u32(0); 1])));
																	v578 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(8 * r))));
																	{ let i = words1(v564); stj_u8(v569, and_r(R(core::array::from_fn(|r| vshlq_u32(v578.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v563).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v573 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v570 {
																		v586 = bsl_r(v569, add_r(v563, splat(1u32 as u32)), v563);
																		(v562, v563, v564) = (v569, v586, v575);
																		continue 'l57;
																	} else {
																		(v492, v493, v494) = (v556, v551, v575);
																		continue 'l47;
																	}
																} else {
																	(v492, v493, v494) = (v556, v551, v564);
																	continue 'l47;
																}
															} else {
																(v492, v493, v494) = (v556, v551, v564);
																continue 'l47;
															}
														}
													} else {
														v497 = v551;
														break 'b55;
													}
												} else {
													v497 = v493;
													break 'b55;
												}
											}
											v498 = (((v151 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v452, 16);
											v500 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v501 = add_r(v500, splat(64u32 as u32));
											v502 = (!7u32);
											v504 = and_r(v501, splat(v502 as u32));
											v505 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v508 = lda_u32(add64(v505, cat_w(v501, R([vdupq_n_u32(0); 1]))), v452);
											v511 = add_r(v504, mul_r(v508, splat((8i64 as i32) as u32)));
											v512 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v515 = add_r(v511, mul_r(splat(8u32 as u32), add_r(v419, v512)));
											v517 = add64(splat64(v498 as u64), cat_w(v515, R([vdupq_n_u32(0); 1])));
											v518 = ld_u32(((cx.fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words1(v515); stj_u64(v452, cat_w(add_r(add_r(v426, v518), v400), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v498 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v523 = (((v151 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46592), iota(0), 16), [(v151 as u64); 8], &v452, 16);
											v525 = ld_u32(((cx.fp as u64).wrapping_add(46600)) as *const u8, iota(0), 16);
											v526 = add_r(v525, splat(72u32 as u32));
											v528 = and_r(v526, splat(v502 as u32));
											v529 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 16);
											v532 = lda_u32(add64(v529, cat_w(v526, R([vdupq_n_u32(0); 1]))), v452);
											v535 = add_r(v528, mul_r(v532, splat((8i64 as i32) as u32)));
											v536 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v539 = add_r(v535, mul_r(splat(8u32 as u32), add_r(v419, v536)));
											{ let i = words1(v539); stj_u64(v452, v298, |j| ((0u64.wrapping_add((v523 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v543 = add_r(v206, v419);
											v544 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v546 = bsl_r(v452, add_r(v543, v544), splat(4294967295u32 as u32));
											(v477, v478) = (v546, v497);
											break 'b48;
										}
									} else {
										(v477, v478) = (splat(4294967295u32 as u32), v242);
										break 'b48;
									}
								}
								'b56: {
									{ let i = words1(a30); stj_u32(v248, v477, |j| ((0u64.wrapping_add((v234 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v481 = bic_r(v248, v451);
									v483 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, bsl_r(v481, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v484 = fla((cx.fp as u64).wrapping_add(44800), 4);
									v486 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v248, bsl_r(v481, splat(0u32 as u32), v400), a30, a31, a27);
									{ let i = words1(iota(0)); stj_u32(v248, splat(v486 as u32), |j| (((cx.fp as u64).wrapping_add(44800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v489 = and_r(v248, v104);
									v490 = any(&v489);
									if v490 {
										v589 = (words1(v206)[first(&v489) & 7] as u32);
										v590 = (words1(v419)[first(&v489) & 7] as u32);
										v591 = (words1(v433)[first(&v489) & 7] as u32);
										v592 = (words1(v426)[first(&v489) & 7] as u32);
										v593 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44800)) as *const u32).add(8 * r))));
										v594 = (((cx.fp as u64).wrapping_add(44800).wrapping_add(first(&v489) as u64 * 4)) as *const u32).read_unaligned();
										i579f34afdc9e7edf(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v489, v151, v589, v590, v483, v591, v592, v594);
										break 'b56;
									} else {
										break 'b56;
									}
								}
								'b64: {
									v599 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38680)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v600 = v599;
									v601 = and_r(v248, v600);
									v602 = ld_u32(((cx.fp as u64).wrapping_add(38684)) as *const u8, iota(0), 32);
									v605 = and_r(v599, cne_r(v602, splat(4294967295u32 as u32)));
									v606 = and_r(v248, v605);
									v607 = any(&v606);
									if v607 {
										'b67: {
											v609 = fla((cx.fp as u64).wrapping_add(45056), 4);
											{ let i = words1(iota(0)); stj_u32(v606, v310, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v611 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38681)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
											v614 = and_r(ceq_r(v611, R([vdupq_n_u32(0); 1])), v316);
											v615 = and_r(v606, v614);
											v616 = bic_r(v606, v614);
											v617 = any(&v615);
											if v617 {
												v623 = fla((cx.fp as u64).wrapping_add(38656), 32);
												v624 = i150b2b54ec85362d(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v615, splat64(v151 as u64), v623, v298);
												v625 = cne_r(v624, splat(4294967295u32 as u32));
												v626 = v625;
												v627 = and_r(v615, v626);
												v628 = add_r(v206, v419);
												v629 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v633 = and_r(v625, clt_r(v624, add_r(v628, v629)));
												v634 = bic_r(v615, v633);
												{ let i = words1(iota(0)); stj_u32(v615, bsl_r(v634, splat(0u32 as u32), v624), |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v639 = v624;
												break 'b67;
											} else {
												v639 = v478;
												break 'b67;
											}
										}
										v640 = and_r(v616, v342);
										v641 = bic_r(v616, v342);
										{ let i = words1(iota(0)); stj_u32(v640, v477, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v643 = and_r(v641, v322);
										v647 = ld_u32(base_on(&v643, 0u64.wrapping_add((v234 as u64))), ix_on(v643, v339), 4);
										{ let i = words1(iota(0)); stj_u32(v643, v647, |j| (((cx.fp as u64).wrapping_add(45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v649 = ld_u32(((cx.fp as u64).wrapping_add(38684)) as *const u8, iota(0), 32);
										v651 = add64(splat64(v169 as u64), cat_w(v649, R([vdupq_n_u32(0); 1])));
										v652 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(45056)) as *const u32).add(8 * r))));
										{ let i = words1(v649); stj_u32(v606, v652, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v620 = v639;
										break 'b64;
									} else {
										v620 = v478;
										break 'b64;
									}
								}
								(v240, v241, v242) = (v248, v256, v620);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v106 {
					v655 = v101.wrapping_add(380u64);
					v656 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v105) as u64 * 176)) as *const u32).read_unaligned();
					(((v655 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v656)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `kill_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia19d72e9bd4786c9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v71: R<1>;
	let mut v76: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v105: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v80: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = mul_r(a4, splat(16u32 as u32));
			v24 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v22); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v22);
			v26 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
			v31 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
			v33 = add_r(v24, sub_r(a5, v26));
			v36 = clt_r(sub_r(a3, v24), v22);
			v37 = bic_r(v0, v36);
			v39 = bsl_r(v37, add_r(v24, v22), a3);
			(v45, v46, v47) = (v0, v24, v33);
			'l3: loop {
				v48 = any(&v45);
				if v48 {
					v51 = clt_r(v46, v39);
					v52 = and_r(v45, v51);
					v53 = any(&v52);
					if v53 {
						'b12: {
							v57 = ceq_r(v46, v26);
							v58 = and_r(v52, v57);
							v59 = bic_r(v52, v58);
							v60 = any(&v59);
							if v60 {
								v65 = clt_r(sub_r(v39, v46), a4);
								v66 = bic_r(v59, v65);
								v68 = bsl_r(v66, add_r(v46, a4), v39);
								(v73, v74, v75) = (v59, v46, v68);
								'l11: loop {
									'b19: {
										v76 = any(&v73);
										if v76 {
											v83 = clt_r(v74, v75);
											v84 = and_r(v73, v83);
											v85 = any(&v84);
											if v85 {
												v89 = R(core::array::from_fn(|r| vshlq_u32(add_r(v74, v75).0[r], vdupq_n_s32(-1))));
												v94 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 1]))), v84);
												v95 = i7d6963baa0c9fd67(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v84, a0, v94, v31);
												v96 = v95;
												v97 = and_r(v84, v96);
												v98 = bic_r(v84, v96);
												v100 = bsl_r(v97, add_r(v89, splat(1u32 as u32)), v74);
												v101 = bsl_r(v98, v89, v75);
												(v73, v74, v75) = (v84, v100, v101);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v80 = bsl_r(v59, add_r(v47, sub_r(v74, v46)), v47);
									v71 = v80;
									break 'b12;
								}
							} else {
								v71 = v47;
								break 'b12;
							}
						}
						if v53 {
							v105 = bsl_r(v52, add_r(v46, a4), v46);
							(v45, v46, v47) = (v52, v105, v71);
							continue 'l3;
						} else {
							v43 = v71;
							break 'b4;
						}
					} else {
						v43 = v47;
						break 'b4;
					}
				} else {
					v43 = v47;
					break 'b4;
				}
			}
		} else {
			v41 = idb3fd2cfbbdfb354(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, a3, a4, a5);
			v43 = v41;
			break 'b4;
		}
	}
	return v43;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1b3b63be4c1d295(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	let mut v17: u32;
	'b3: {
		v1 = k;
		v8 = ie2aaa09841fb0879(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
		v10 = (v8.wrapping_shr(32u64 as u32) as u32);
		v12 = i85ae3e81ea04a74c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
		if ((v12 < 1u32)) {
			v17 = 1u32;
			break 'b3;
		} else {
			v17 = v12;
			break 'b3;
		}
	}
	return v17;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1bd0fbc9f61066a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v119: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v137: R<1>;
	'b5: {
		v8 = k;
		v23 = (l64(a0)[first(&v8) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = (l64(a1)[first(&v8) & 7] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v8, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v8) & 7] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v8, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v39 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
			v40 = i4e7c320e8af11187(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v39);
			v41 = mul_r(v39, splat(8u32 as u32));
			v42 = sub_r(a3, v41);
			v44 = ceq_r(v42, splat(0u32 as u32));
			v45 = and_r(v8, v44);
			v46 = lo::<1, 2>(v40);
			v47 = bic_r(v8, v45);
			v48 = any(&v47);
			if v48 {
				'b10: {
					v54 = idc47c89245ae1cbc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v47, a0, a1, a2, 1u32);
					v56 = ceq_r(v54, splat(1u32 as u32));
					v57 = and_r(v47, v56);
					v58 = any(&v57);
					if v58 {
						v62 = ie02b4facf359568c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v57, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v64 = i0ff4693c8e8e1ea6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v57, a0, v62, and_r(v41, splat(1023u32 as u32)), 8u32);
						v65 = (!0u64);
						v69 = shrv64(splat64(v65 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v42), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v71 = and_r(v69, splat64(((!255u64)) as u64));
						v72 = and_r(v64, v71);
						v73 = mvn_r(v72);
						v81 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v73, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v73)), splat64(9259542123273814144u64 as u64)), v71), splat64(0u64 as u64));
						v82 = and_r(v57, v81);
						v83 = any(&v82);
						if v83 {
							v91 = and_r(v72, splat64(71777214294589695u64 as u64));
							v95 = bsl_w(v82, add64(v91, and_r(shr64(v72, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v72);
							v96 = and_r(v95, splat64(281470681808895u64 as u64));
							v100 = bsl_w(v82, add64(v96, and_r(shr64(v95, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v72);
							v101 = and_r(v100, splat64(4294967295u64 as u64));
							v107 = bsl_r(v82, (lo::<1, 2>(add64(v40, bsl_w(v82, add64(v101, shr64(v100, (32u64 as u32) % 64)), v72)))), v46);
							v108 = orr_r(v45, v82);
							(v86, v87) = (v108, v107);
							break 'b10;
						} else {
							(v86, v87) = (v45, v46);
							break 'b10;
						}
					} else {
						(v86, v87) = (v45, v46);
						break 'b10;
					}
				}
				v88 = bic_r(v47, v86);
				v89 = any(&v88);
				if v89 {
					v111 = add_r(v41, splat(1u32 as u32));
					(v114, v115, v116) = (v88, v111, v40);
					'l13: loop {
						'b18: {
							v117 = any(&v114);
							if v117 {
								v124 = cle_r(v115, a3);
								v125 = and_r(v114, v124);
								v126 = any(&v125);
								if v126 {
									v129 = i4a20f252945ed632(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v125, a0, a1, a2, 1u32, v115);
									v131 = bsl_w(v125, add64(v116, v129), v116);
									v132 = bic_r(v125, v86);
									v133 = any(&v132);
									if v133 {
										v137 = bsl_r(v132, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116) = (v132, v137, v131);
										continue 'l13;
									} else {
										v119 = v131;
										break 'b18;
									}
								} else {
									v119 = v116;
									break 'b18;
								}
							} else {
								v119 = v116;
								break 'b18;
							}
						}
						v121 = bsl_r(v88, (lo::<1, 2>(v119)), v87);
						v52 = v121;
						break 'b5;
					}
				} else {
					v52 = v87;
					break 'b5;
				}
			} else {
				v52 = v46;
				break 'b5;
			}
		} else {
			v50 = i6e5f66eb3083a606(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v23, v27, v32, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `order_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1c80b2e44f5f285(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i6ab5069bb251784b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1fd564afa0a4b79(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = ib4c7bb1b491ed583(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia233bdcdeabeb976(cx: Cx) {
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
	i33ca521f660a4f52(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

