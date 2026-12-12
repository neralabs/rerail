//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `scanFlatTreesKernel`'s chunk of every lane.
pub(super) unsafe fn i8be5769c05736a6c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<4>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 4]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u32).read_unaligned();
		v14 = (((v1 as u64)) as *const u32).read_unaligned();
		if ((v3 != 0)) {
			v17 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v21 = (((v3.wrapping_add((((v4 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 >= v21)) {
				return;
			} else {
				v26 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v31 = (((v3.wrapping_add((((v4.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v26 >= v31)) {
					return;
				} else {
					v35 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v40 = (((v3.wrapping_add((((v4.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 >= v40)) {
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
	v45 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v0, v47);
	v49 = any(&v48);
	if v49 {
		if v49 {
			if ((0u32 < v14)) {
				(v53, v54, v55, v56) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v59 = v2.wrapping_add((((v53 as u64)).wrapping_mul(32u64)));
					(((v59 as u64)) as *mut u32).write_unaligned(v54);
					(((v59.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v55);
					(((v59.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v56);
					v66 = (((v59.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v67 = v54.wrapping_add(v66);
					v69 = (((v59.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v70 = v55.wrapping_add(v69);
					v72 = (((v59.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v73 = v56.wrapping_add(v72);
					if v49 {
						v80 = v53.wrapping_add(1u32);
						if v49 {
							if ((v80 < v14)) {
								(v53, v54, v55, v56) = (v80, v67, v70, v73);
								continue 'l16;
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			} else {
				return;
			}
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i9031b94c499172d6(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<4>;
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
	let mut v20: u32;
	let mut v38: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v81: R<4>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v114: u16;
	let mut v116: u16;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v148: u64;
	let mut v150: R<4>;
	let mut v151: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v158: u32;
	let mut v162: u32;
	let mut v159: u32;
	let mut v160: bool;
	let mut v163: bool;
	let mut v174: u32;
	let mut v644: bool;
	let mut v167: u32;
	let mut v183: bool;
	let mut v647: bool;
	let mut v650: bool;
	let mut v168: bool;
	let mut v636: u32;
	let mut v187: u32;
	let mut v188: u32;
	let mut v189: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v652: R<4>;
	let mut v655: R<4>;
	let mut v191: u32;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v199: R<8>;
	let mut v200: R<4>;
	let mut v203: R<4>;
	let mut v207: bool;
	let mut v656: R<4>;
	let mut v657: R<4>;
	let mut v658: bool;
	let mut v211: R<4>;
	let mut v215: R<4>;
	let mut v213: bool;
	let mut v605: R<4>;
	let mut v608: R<4>;
	let mut v660: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: u16;
	let mut v219: i32;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: u32;
	let mut v227: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v609: R<4>;
	let mut v610: R<4>;
	let mut v611: bool;
	let mut v256: u32;
	let mut v257: bool;
	let mut v260: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v251: R<4>;
	let mut v281: R<4>;
	let mut v274: u16;
	let mut v275: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v261: R<4>;
	let mut v263: R<4>;
	let mut v264: R<4>;
	let mut v265: R<4>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: bool;
	let mut v619: u64;
	let mut v622: u32;
	let mut v623: u32;
	let mut v630: u64;
	let mut v634: R<4>;
	let mut v292: bool;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: u32;
	let mut v290: bool;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v520: u32;
	let mut v521: u32;
	let mut v522: R<4>;
	let mut v523: R<4>;
	let mut v524: u32;
	let mut v525: u32;
	let mut v527: u32;
	let mut v533: u32;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u64;
	let mut v298: i32;
	let mut v300: i32;
	let mut v303: bool;
	let mut v535: i32;
	let mut v536: u32;
	let mut v543: R<4>;
	let mut v544: u32;
	let mut v539: R<4>;
	let mut v540: R<4>;
	let mut v541: bool;
	let mut v403: R<8>;
	let mut v404: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v414: bool;
	let mut v550: R<4>;
	let mut v551: R<4>;
	let mut v552: bool;
	let mut v554: R<4>;
	let mut v555: u32;
	let mut v557: R<4>;
	let mut v560: R<4>;
	let mut v597: u32;
	let mut v305: R<4>;
	let mut v312: u64;
	let mut v314: u32;
	let mut v315: u32;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u64;
	let mut v327: u32;
	let mut v329: u32;
	let mut v330: bool;
	let mut v419: R<8>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v425: R<8>;
	let mut v427: R<4>;
	let mut v429: R<4>;
	let mut v432: R<8>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v441: R<4>;
	let mut v442: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v451: R<4>;
	let mut v455: R<4>;
	let mut v458: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v463: R<4>;
	let mut v464: bool;
	let mut v567: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v571: R<4>;
	let mut v574: R<8>;
	let mut v580: R<8>;
	let mut v581: R<8>;
	let mut v582: R<4>;
	let mut v586: R<4>;
	let mut v588: R<8>;
	let mut v589: R<4>;
	let mut v593: R<4>;
	let mut v562: R<4>;
	let mut v563: R<4>;
	let mut v333: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: bool;
	let mut v474: R<4>;
	let mut v341: bool;
	let mut v483: R<4>;
	let mut v487: R<8>;
	let mut v489: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v497: R<4>;
	let mut v504: R<4>;
	let mut v507: R<4>;
	let mut v476: R<4>;
	let mut v477: R<4>;
	let mut v480: R<4>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v349: R<4>;
	let mut v350: R<4>;
	let mut v353: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v359: R<4>;
	let mut v364: R<4>;
	let mut v511: R<4>;
	let mut v369: R<4>;
	let mut v372: R<4>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v378: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v389: R<4>;
	let mut v396: R<4>;
	let mut v399: R<4>;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v38 = 0u32;
		v44 = (((v3 as u64)) as *const u32).read_unaligned();
		v46 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v51 = (v19 != 0);
		if v51 {
			v53 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v57 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v53 >= v57)) {
				return;
			} else {
				v62 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v67 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v62 >= v67)) {
					return;
				} else {
					v71 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v76 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v71 >= v76)) {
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
	'b12: {
		v81 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v51 {
			v86 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v88 = v86.wrapping_mul(v87);
			v92 = v88;
			break 'b12;
		} else {
			v90 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v92 = v90;
			break 'b12;
		}
	}
	v93 = iota(cx.lid0);
	v94 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v94 >= v44)) {
		return;
	} else {
		v98 = (v94 as u64);
		v99 = v98.wrapping_mul(28u64);
		v100 = v5.wrapping_add(v99);
		v102 = (((v100.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v102 != 0u32)) {
			return;
		} else {
			v107 = (((v100.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v107 == 0u32)) {
				return;
			} else {
				'b22: {
					v111 = v4.wrapping_add(v99);
					v112 = (((v100 as u64)) as *const u32).read_unaligned();
					v114 = (v112.wrapping_sub(1u32) as u16);
					v116 = (((v111.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
					v117 = (v116 as u32);
					v119 = v46.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
					v123 = v6.wrapping_add((((v94.wrapping_mul(v46) as u64)).wrapping_mul(2u64)));
					v127 = v7.wrapping_add((((v94.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
					v129 = v8.wrapping_add(v98.wrapping_mul(4u64));
					v133 = v9.wrapping_add((((v94.wrapping_mul(v119) as u64)).wrapping_mul(16u64)));
					v135 = (v94.wrapping_mul(v48) as u64);
					v136 = v10.wrapping_add(v135);
					v138 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
					v143 = v13.wrapping_add(v135.wrapping_mul(8u64));
					v148 = v18.wrapping_add((((v117.wrapping_mul(v46).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
					v150 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v81.0[r], vdupq_n_s32(-4)); r += 1; } R(_o) }).0[0]); vst1q_u32(_ka.as_mut_ptr(), v2.0[0]); splat(if _ka[0] != 0 { _a[0] } else { 0 }) };
					v151 = v92.checked_div(16u32).unwrap_or(0);
					v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
					v154 = (words4(v150)[first(&v2) & 15] as u32);
					if ((v154 < v153)) {
						(v157, v158) = (v154, 0u32);
						'l21: loop {
							'b32: {
								'b29: {
									v159 = (v114 as u32);
									v160 = (v159 != 0u32);
									if v160 {
										v174 = (((v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((((v174.wrapping_shr(((v157 & 31u32)) as u32) & 1u32)) == 0u32)) {
											v167 = v158;
											break 'b32;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v183 = any(&v2);
								if v183 {
									'b45: {
										if v183 {
											(v187, v188, v189) = (0u32, 0u32, v158);
											'l44: loop {
												'b55: {
													v191 = v157.wrapping_mul(32u32).wrapping_add(v187);
													v192 = add_r(splat(v191 as u32), v93);
													v193 = clt_r(v192, splat(v46 as u32));
													v194 = v193;
													v195 = and_r(v2, v194);
													v196 = bic_r(v2, v194);
													v199 = add64(splat64(v123 as u64), mul64(cat_w(v192, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64)));
													v200 = ld_i16(base_on(&v195, 0u64.wrapping_add((v123 as u64))), ix_on(v195, v192), 2);
													v203 = and_r(bsl_r(v196, splat(0u32 as u32), v200), splat(0xffff));
													if v160 {
														v211 = v203;
														v215 = v211;
														break 'b55;
													} else {
														'b61: {
															v213 = any(&v195);
															if v213 {
																v227 = mul_r(splat(2u32 as u32), v192);
																v231 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v195, v227), 4);
																v232 = v231;
																v233 = and_r(v232, splat((2147483647i64 as i32) as u32));
																v234 = add_r(v227, splat(1u32 as u32));
																v238 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v195, v234), 4);
																v239 = v238;
																v243 = bsl_r(v195, ceq_r(orr_r(v233, and_r(v239, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v193);
																v246 = v243;
																break 'b61;
															} else {
																v246 = v193;
																break 'b61;
															}
														}
														v247 = v246;
														v248 = bic_r(v2, v247);
														v251 = bsl_r(v248, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
														v215 = v251;
														break 'b55;
													}
												}
												'b66: {
													v216 = and_r(v215, splat(0xffff));
													v217 = v216;
													v218 = ((-1i64 as i32) as u16);
													v219 = (v218 as i32);
													v221 = and_r(v193, cne_r(v217, splat(v219 as u32)));
													v222 = v221;
													v223 = and_r(v2, v222);
													v224 = bits(&v223) as u32;
													if ((v224 != 0u32)) {
														'b69: {
															v256 = ((((v224 & 0u32.wrapping_sub(v224))).wrapping_sub(1u32)).count_ones() as u32);
															v257 = (v159 == 0u32);
															if v257 {
																v281 = splat(0u32 as u32);
																break 'b69;
															} else {
																v274 = (v256 as u16);
																v275 = v216;
																v277 = { let v = words4(v275); let l = words4(splat(((v274 as u32)) as u32)); let b = bits(&v2); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
																v279 = v277;
																v281 = v279;
																break 'b69;
															}
														}
														'b75: {
															if v257 {
																v292 = v257;
																break 'b75;
															} else {
																v287 = and_r(v221, cne_r(v216, v281));
																v288 = and_r(v2, v287);
																v289 = bits(&v288) as u32;
																v290 = (v289 == 0u32);
																v292 = v290;
																break 'b75;
															}
														}
														if v292 {
															'b92: {
																v294 = (words4(v281)[first(&v2) & 15] as u32);
																v295 = (v294 as u64);
																v297 = v143.wrapping_add(v295.wrapping_mul(8u64));
																v298 = (((v297 as u64)) as *const i32).read_unaligned();
																v300 = (((v297.wrapping_add(4u64) as u64)) as *const i32).read_unaligned();
																if ((v298 == (-1i64 as i32))) {
																	break 'b92;
																} else {
																	if ((v300 == (-1i64 as i32))) {
																		break 'b92;
																	} else {
																		'b108: {
																			v312 = v141.wrapping_add(v295.wrapping_mul(40u64));
																			v314 = (((v312.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																			v315 = (v314 & 65535u32);
																			v316 = v314.wrapping_shr(16u32 as u32);
																			v318 = ((v315 as u64)).wrapping_mul(4u64);
																			v320 = (((v17.wrapping_add(v318) as u64)) as *const u32).read_unaligned();
																			v322 = (((v15.wrapping_add(v318) as u64)) as *const u32).read_unaligned();
																			v325 = v14.wrapping_add((((v322 as u64)).wrapping_mul(4u64)));
																			v327 = (((v16.wrapping_add(v318) as u64)) as *const u32).read_unaligned();
																			v329 = 1u32.wrapping_shl(v327 as u32).wrapping_sub(1u32);
																			v330 = (v320 == 2u32);
																			if v330 {
																				v333 = (((v312.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																				v337 = v12.wrapping_add((((v333.wrapping_mul(16u32) as u64)).wrapping_mul(4u64)));
																				v340 = v337;
																				break 'b108;
																			} else {
																				v340 = v12;
																				break 'b108;
																			}
																		}
																		v341 = any(&v223);
																		if v341 {
																			'b117: {
																				v343 = mul_r(splat(v327 as u32), v192);
																				v344 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v343.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																				v345 = and_r(v343, splat(31u32 as u32));
																				v349 = ld_u32((0u64.wrapping_add((v325 as u64))) as *const u8, ix_on(v223, v344), 4);
																				v350 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v349.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v345.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
																				v353 = cgt_r(add_r(v345, splat(v327 as u32)), splat(32u32 as u32));
																				v354 = and_r(v223, v353);
																				v355 = add_r(v344, splat(1u32 as u32));
																				v359 = ld_u32(base_on(&v354, 0u64.wrapping_add((v325 as u64))), ix_on(v354, v355), 4);
																				v364 = and_r(bsl_r(v354, orr_r(v350, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v359.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v345).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v350), splat(v329 as u32));
																				if ((v320 == 1u32)) {
																					v369 = and_r(cge_r(v364, splat(v316 as u32)), splat(1));
																					v372 = v369;
																					break 'b117;
																				} else {
																					if v330 {
																						v381 = and_r(v364, splat(0xffff));
																						v382 = clt_r(v381, splat(512u32 as u32));
																						v383 = v382;
																						v384 = and_r(v223, v383);
																						v385 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v381.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																						v389 = ld_u32(base_on(&v384, 0u64.wrapping_add((v340 as u64))), ix_on(v384, v385), 4);
																						v396 = and_r(ceq_r(and_r(v382, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v389.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v381, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 4])), splat(1));
																						v372 = v396;
																						break 'b117;
																					} else {
																						v399 = and_r(cne_r(v364, splat(v316 as u32)), splat(1));
																						v372 = v399;
																						break 'b117;
																					}
																				}
																			}
																			v374 = cne_r(v372, R([vdupq_n_u32(0); 4]));
																			v375 = bic_r(v223, v374);
																			v378 = bsl_r(v223, and_r(bsl_r(v375, splat(v298 as u32), splat(v300 as u32)), splat(0xffff)), v216);
																			v260 = v378;
																			break 'b66;
																		} else {
																			v260 = v216;
																			break 'b66;
																		}
																	}
																}
															}
															v305 = bsl_r(v223, splat(v218 as u32), v216);
															v260 = v305;
															break 'b66;
														} else {
															v303 = any(&v223);
															if v303 {
																v403 = add64(splat64(v143 as u64), mul64(cat_w(v216, R([vdupq_n_u32(0); 4])), splat64(8u64 as u64)));
																v404 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v223, v216), 8);
																v406 = ld_u32((0u64.wrapping_add((v143 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v223, v216), 8);
																v407 = ceq_r(v404, splat((-1i64 as i32) as u32));
																v410 = orr_r(v407, ceq_r(v406, splat((-1i64 as i32) as u32)));
																v411 = and_r(v223, v410);
																v412 = bic_r(v223, v410);
																v413 = bsl_r(v411, splat(v218 as u32), v216);
																v414 = any(&v412);
																if v414 {
																	'b111: {
																		v419 = add64(splat64(v141 as u64), mul64(cat_w(v413, R([vdupq_n_u32(0); 4])), splat64(40u64 as u64)));
																		v421 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v412, v413), 40);
																		v422 = and_r(v421, splat(65535u32 as u32));
																		v423 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v421.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																		v425 = mul64(cat_w(v422, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
																		v427 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v412, v422), 4);
																		v429 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v412, v422), 4);
																		v432 = add64(splat64(v14 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																		v434 = ld_u32((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v412, v422), 4);
																		v435 = mul_r(v434, v192);
																		v436 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v435.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) };
																		v437 = and_r(v435, splat(31u32 as u32));
																		v441 = lda_u32(add64(v432, mul64(cat_w(v436, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v412);
																		v442 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v441.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v437.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
																		v445 = cgt_r(add_r(v437, v434), splat(32u32 as u32));
																		v446 = and_r(v412, v445);
																		v451 = lda_u32(add64(v432, mul64(cat_w(add_r(v436, splat(1u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v446);
																		v455 = bsl_r(v446, orr_r(v442, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v451.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v437).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v442);
																		v458 = and_r(v455, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v434.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)));
																		v460 = ceq_r(v427, splat(1u32 as u32));
																		v461 = bic_r(v412, v460);
																		v463 = and_r(cge_r(v458, v423), splat(1));
																		v464 = any(&v461);
																		if v464 {
																			'b114: {
																				v468 = ceq_r(v427, splat(2u32 as u32));
																				v469 = and_r(v461, v468);
																				v470 = bic_r(v461, v468);
																				v471 = any(&v469);
																				if v471 {
																					v483 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v469, v413), 40);
																					v487 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v483, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
																					v489 = and_r(v458, splat(0xffff));
																					v490 = clt_r(v489, splat(512u32 as u32));
																					v491 = v490;
																					v492 = and_r(v469, v491);
																					v497 = lda_u32(add64(v487, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v489.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v492);
																					v504 = and_r(ceq_r(and_r(v490, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v497.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v489, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 4])), splat(1));
																					v507 = v504;
																					break 'b114;
																				} else {
																					v507 = splat(v38 as u32);
																					break 'b114;
																				}
																			}
																			v511 = bsl_r(v461, bsl_r(v470, and_r(cne_r(v458, v423), splat(1)), v507), v463);
																			v474 = v511;
																			break 'b111;
																		} else {
																			v474 = v463;
																			break 'b111;
																		}
																	}
																	v476 = cne_r(v474, R([vdupq_n_u32(0); 4]));
																	v477 = bic_r(v412, v476);
																	v480 = bsl_r(v412, and_r(bsl_r(v477, v404, v406), splat(0xffff)), v413);
																	v260 = v480;
																	break 'b66;
																} else {
																	v260 = v413;
																	break 'b66;
																}
															} else {
																v260 = v216;
																break 'b66;
															}
														}
													} else {
														v260 = v216;
														break 'b66;
													}
												}
												'b74: {
													v261 = v260;
													v263 = and_r(v193, cne_r(v261, v217));
													v264 = cne_r(v261, splat(v219 as u32));
													v265 = and_r(v263, v264);
													v269 = and_r(v193, cne_r(v261, v203));
													v270 = and_r(v2, v269);
													v271 = any(&v270);
													if v271 {
														stj_u16(v270, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v260.0[r])))); r += 1; } R(_o) }), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v191 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
														break 'b74;
													} else {
														break 'b74;
													}
												}
												'b82: {
													v518 = and_r(v193, v264);
													v519 = and_r(v2, v518);
													v520 = bits(&v519) as u32;
													v521 = (v188 | v520);
													v522 = v265;
													v523 = and_r(v2, v522);
													v524 = bits(&v523) as u32;
													v525 = (v524.count_ones() as u32);
													v527 = (((v525 as u16)) as u32);
													if ((v527 != 0u32)) {
														'b87: {
															if ((v151 == 1u32)) {
																v535 = (v189 as i32);
																v536 = v189.wrapping_add(v527);
																(v543, v544) = (splat(v535 as u32), v536);
																break 'b87;
															} else {
																'b99: {
																	v539 = ceq_r(v93, splat(0u32 as u32));
																	v540 = and_r(v2, v539);
																	v541 = any(&v540);
																	if v541 {
																		v554 = { let b = bits(&v540); let x = (v527 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
																		v555 = (words4(v554)[first(&v540) & 15] as u32);
																		v557 = bsl_r(v540, splat(((v555 as i32)) as u32), splat((0i64 as i32) as u32));
																		v560 = v557;
																		break 'b99;
																	} else {
																		v560 = splat((0i64 as i32) as u32);
																		break 'b99;
																	}
																}
																v562 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v560.0[0]); vst1q_u32(_ka.as_mut_ptr(), v2.0[0]); splat(if _ka[0] != 0 { _a[0] } else { 0 }) };
																v563 = v562;
																(v543, v544) = (v563, v189);
																break 'b87;
															}
														}
														v550 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vpopcntq_u32(and_r(splat(v524 as u32), sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
														v551 = v550;
														v552 = any(&v523);
														if v552 {
															v567 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v523, v260), 1);
															v568 = v567;
															v569 = v543;
															v571 = add_r(v569, v551);
															v574 = add64(splat64(v133 as u64), mul64(cat_w(v571, R([vdupq_n_u32(0); 4])), splat64(16u64 as u64)));
															{ let i = words4(v571); stj_u32(v523, v192, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															{ let i = words4(v571); stj_u16(v523, v260, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															{ let i = words4(v571); stj_u16(v523, v568, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															v580 = add64(v574, splat64(8u64 as u64));
															v581 = add64(v580, splat64(0u64 as u64));
															v582 = mul_r(splat(2u32 as u32), v192);
															v586 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v523, v582), 4);
															{ let i = words4(v571); stj_u32(v523, v586, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															v588 = add64(v580, splat64(4u64 as u64));
															v589 = add_r(v582, splat(1u32 as u32));
															v593 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v523, v589), 4);
															{ let i = words4(v571); stj_u32(v523, v593, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															v533 = v544;
															break 'b82;
														} else {
															v533 = v544;
															break 'b82;
														}
													} else {
														v533 = v189;
														break 'b82;
													}
												}
												if v183 {
													v597 = v187.wrapping_add(16u32);
													if v183 {
														if ((v597 < 32u32)) {
															(v187, v188, v189) = (v597, v521, v533);
															continue 'l44;
														} else {
															(v205, v206) = (v521, v533);
															break 'b45;
														}
													} else {
														(v205, v206) = (v521, v533);
														break 'b45;
													}
												} else {
													(v205, v206) = (v521, v533);
													break 'b45;
												}
											}
										} else {
											(v205, v206) = (0u32, v158);
											break 'b45;
										}
									}
									'b58: {
										v207 = (v205 == 0u32);
										if v207 {
											v605 = ceq_r(v93, splat(0u32 as u32));
											v608 = v605;
											break 'b58;
										} else {
											v608 = splat(if v207 { u32::MAX } else { 0 });
											break 'b58;
										}
									}
									v609 = v608;
									v610 = and_r(v2, v609);
									v611 = any(&v610);
									if v611 {
										if ((v151 == 1u32)) {
											v619 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
											v622 = (!1u32.wrapping_shl(((v157 & 31u32)) as u32));
											v623 = (((v619 as u64)) as *const u32).read_unaligned();
											(((v619 as u64)) as *mut u32).write_unaligned(((v623 & v622)));
											v167 = v206;
											break 'b32;
										} else {
											v630 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
											{ let b = bits(&v610); let xs = words4(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v630 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
											v167 = v206;
											break 'b32;
										}
									} else {
										v167 = v206;
										break 'b32;
									}
								} else {
									v167 = v158;
									break 'b32;
								}
							}
							v168 = any(&v2);
							if v168 {
								v636 = v157.wrapping_add(v151);
								if v168 {
									if ((v636 < v153)) {
										(v157, v158) = (v636, v167);
										continue 'l21;
									} else {
										v162 = v167;
										break 'b22;
									}
								} else {
									v162 = v167;
									break 'b22;
								}
							} else {
								v162 = v167;
								break 'b22;
							}
						}
					} else {
						v162 = 0u32;
						break 'b22;
					}
				}
				v163 = any(&v2);
				if v163 {
					'b35: {
						v644 = (v151 == 1u32);
						if v644 {
							v647 = (v162 != 0u32);
							v650 = v647;
							break 'b35;
						} else {
							v650 = v644;
							break 'b35;
						}
					}
					'b46: {
						if v650 {
							v652 = ceq_r(v93, splat(0u32 as u32));
							v655 = v652;
							break 'b46;
						} else {
							v655 = splat(if v650 { u32::MAX } else { 0 });
							break 'b46;
						}
					}
					v656 = v655;
					v657 = and_r(v2, v656);
					v658 = any(&v657);
					if v658 {
						{ let b = bits(&v657); if b != 0 { let x = (v162 as u32); let _ = AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
						return;
					} else {
						return;
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `markCodesKernel`'s chunk of some lanes.
pub(super) unsafe fn i939461cc69e63159(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<4>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v10: u32;
	let mut v12: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v29: u32;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v10 = (((v2 as u64)) as *const u32).read_unaligned();
		v12 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v15 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v19 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v15 >= v19)) {
				return;
			} else {
				v24 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v29 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v24 >= v29)) {
					return;
				} else {
					v33 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v38 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v33 >= v38)) {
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
	v43 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v45 = cge_r(v43, splat(v10 as u32));
	v46 = and_r(v1, v45);
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v53 = ld_u32((0u64.wrapping_add((v3 as u64))) as *const u8, ix_on(v47, v43), 4);
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let i = words4(v57); stj_u32(v47, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i93e88d58095724bc(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<4>;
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
	let mut v20: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v80: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: i32;
	let mut v123: f32;
	let mut v124: u64;
	let mut v125: i32;
	let mut v127: f32;
	let mut v128: f32;
	let mut v129: u32;
	let mut v133: u64;
	let mut v136: u32;
	let mut v141: u64;
	let mut v144: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: i32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: u8;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u8;
	let mut v185: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: i16;
	let mut v201: u32;
	let mut v203: u16;
	let mut v206: u8;
	let mut v209: u8;
	let mut v210: u64;
	let mut v211: i16;
	let mut v212: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v263: u32;
	let mut v234: u32;
	let mut v235: u32;
	let mut v442: u64;
	let mut v443: u64;
	let mut v445: u64;
	let mut v448: u32;
	let mut v450: u64;
	let mut v452: u64;
	let mut v454: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v267: u64;
	let mut v272: u32;
	let mut v274: bool;
	let mut v236: u32;
	let mut v237: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v251: u64;
	let mut v253: u64;
	let mut v257: u64;
	let mut v458: u64;
	let mut v459: i16;
	let mut v476: bool;
	let mut v477: u32;
	let mut v223: bool;
	let mut v278: u32;
	let mut v286: i32;
	let mut v298: i32;
	let mut v289: u64;
	let mut v292: u32;
	let mut v294: u8;
	let mut v464: u64;
	let mut v467: u64;
	let mut v469: i16;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: u32;
	let mut v276: u32;
	let mut v300: u64;
	let mut v302: u64;
	let mut v304: u32;
	let mut v310: u64;
	let mut v317: u64;
	let mut v479: u32;
	let mut v480: i16;
	let mut v482: u32;
	let mut v485: u64;
	let mut v486: u64;
	let mut v488: u64;
	let mut v489: u32;
	let mut v531: u64;
	let mut v532: u64;
	let mut v537: u64;
	let mut v542: u32;
	let mut v544: u32;
	let mut v545: u32;
	let mut v546: u32;
	let mut v547: u64;
	let mut v548: i32;
	let mut v550: f32;
	let mut v551: u64;
	let mut v552: i32;
	let mut v554: f32;
	let mut v555: f32;
	let mut v556: u32;
	let mut v559: u64;
	let mut v565: u64;
	let mut v571: u64;
	let mut v321: i16;
	let mut v338: bool;
	let mut v339: u32;
	let mut v494: u64;
	let mut v495: i16;
	let mut v326: u64;
	let mut v329: u64;
	let mut v331: i16;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v500: u64;
	let mut v501: i16;
	let mut v341: u32;
	let mut v342: i16;
	let mut v344: u32;
	let mut v347: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v351: u32;
	let mut v398: u64;
	let mut v399: u64;
	let mut v404: u64;
	let mut v409: u32;
	let mut v411: u32;
	let mut v412: u32;
	let mut v413: u32;
	let mut v414: u64;
	let mut v415: i32;
	let mut v417: f32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v421: f32;
	let mut v422: f32;
	let mut v423: u32;
	let mut v426: u64;
	let mut v432: u64;
	let mut v435: u64;
	let mut v506: u64;
	let mut v507: i32;
	let mut v508: u64;
	let mut v509: i32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v514: u64;
	let mut v515: i32;
	let mut v516: u64;
	let mut v517: i32;
	let mut v362: u64;
	let mut v363: i16;
	let mut v522: u64;
	let mut v523: i32;
	let mut v524: u64;
	let mut v525: i32;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: i32;
	let mut v372: u64;
	let mut v373: i32;
	let mut v380: u64;
	let mut v381: i32;
	let mut v382: u64;
	let mut v383: i32;
	let mut v389: u64;
	let mut v390: i32;
	let mut v391: u64;
	let mut v392: i32;
	'b5: {
		v6 = k;
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v26 = (cx.tg as u64).wrapping_add(0);
		v27 = (cx.tg as u64).wrapping_add(128);
		v28 = (cx.tg as u64).wrapping_add(256);
		v29 = (cx.tg as u64).wrapping_add(288);
		v44 = false;
		v45 = (((v7 as u64)) as *const u32).read_unaligned();
		v47 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v52 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v56 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 >= v56)) {
				return;
			} else {
				v61 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v66 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v61 >= v66)) {
					return;
				} else {
					v70 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v75 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v70 >= v75)) {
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
	v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v80 >= v45)) {
		return;
	} else {
		v84 = (fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (fp as u64).wrapping_add(14108);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		if ((((v90 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v99 = v15.wrapping_add((((v80.checked_div(v47).unwrap_or(0).wrapping_mul(v47) as u64)).wrapping_mul(32u64)));
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v102 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v84 as u64)) as *const u32).read_unaligned();
			v106 = v105.wrapping_sub(v100);
			v107 = (fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (fp as u64).wrapping_add(17156);
				v125 = (((v124 as u64)) as *const i32).read_unaligned();
				v127 = (((v125 as f32)) * f32::from_bits(813694976u32));
				v128 = (v123 + v127);
				v129 = (((v107 as u64)) as *const u32).read_unaligned();
				v133 = v17.wrapping_add((((v129.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v133 as u64)) as *mut f32).write_unaligned(((v123 / v128)));
				v136 = (((v107 as u64)) as *const u32).read_unaligned();
				v141 = v17.wrapping_add((((v136.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v141 as u64)) as *mut f32).write_unaligned(((v127 / v128)));
				v144 = v87.wrapping_add(24u64);
				(((v144 as u64)) as *mut i32).write_unaligned(((((v109 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v150 = (fp as u64).wrapping_add(17152);
				v152 = v9.wrapping_add(v85.wrapping_mul(28u64));
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 28);
				v157 = v11.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(8u64)));
				v158 = (((v150 as u64)) as *const u32).read_unaligned();
				v159 = v26.wrapping_add(0u64);
				v161 = (((v157.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v159 as u64)) as *mut u32).write_unaligned(v161);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v170, v171, v172, v173, v174) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v175 = v170.wrapping_sub(1u32);
						v176 = (v175 as u64);
						v177 = v176.wrapping_mul(4u64);
						v179 = (((v26.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
						v181 = (((v28.wrapping_add(v176) as u64)) as *const u8).read_unaligned();
						v182 = (v181 as u32);
						v183 = v29.wrapping_add(v176);
						v184 = (((v183 as u64)) as *const u8).read_unaligned();
						v185 = (v184 as u32);
						if ((v185 == 0u32)) {
							'b24: {
								v191 = (fp as u64).wrapping_add(21248);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (fp as u64).wrapping_add(21252);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (fp as u64).wrapping_add(21254);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									v225 = v112.wrapping_add(v171);
									v226 = (((v110 as u64)) as *const u32).read_unaligned();
									v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
									v229 = (fp as u64).wrapping_add(21284);
									v230 = (((v229 as u64)) as *const u32).read_unaligned();
									v231 = v230.wrapping_mul(16u32);
									v263 = 0u32;
									'l23: loop {
										'b39: {
											v267 = v18.wrapping_add((((v228.wrapping_add(v263) as u64)).wrapping_mul(4u64)));
											v272 = (((v13.wrapping_add((((v231.wrapping_add(v263) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v267 as u64)) as *mut u32).write_unaligned(v272);
											v274 = any(&v6);
											if v274 {
												v278 = v263.wrapping_add(1u32);
												if v274 {
													if ((v278 < 16u32)) {
														v263 = v278;
														continue 'l23;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										}
										v276 = v171.wrapping_add(1u32);
										(v234, v235) = (v225, v276);
										break 'b24;
									}
								} else {
									(v234, v235) = (v212, v171);
									break 'b24;
								}
							}
							'b40: {
								v236 = v172.wrapping_add(1u32);
								v237 = (((v84 as u64)) as *const u32).read_unaligned();
								v238 = v237.wrapping_add(v172);
								v241 = (((v106.wrapping_add(v172) as i32)) as u32);
								v242 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 16);
								(((v242 as u64)) as *mut u16).write_unaligned(v203);
								v245 = (fp as u64).wrapping_add(24578);
								(((v245 as u64)) as *mut u8).write_unaligned(v206);
								v247 = (fp as u64).wrapping_add(24579);
								(((v247 as u64)) as *mut u8).write_unaligned(v209);
								v249 = (fp as u64).wrapping_add(24580);
								(((v249 as u64)) as *mut u32).write_unaligned(v234);
								v251 = (fp as u64).wrapping_add(24584);
								(((v251 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = (fp as u64).wrapping_add(24588);
								(((v253 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v257 = v16.wrapping_add((((v238 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v242 as u64) as *const u8, (v257 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v177) as u64)) as *mut u32).write_unaligned(v238);
								if ((v170 == 1u32)) {
									v286 = (v241 as i32);
									v298 = v286;
									break 'b40;
								} else {
									v289 = (v175.wrapping_sub(1u32) as u64);
									v292 = (((v27.wrapping_add(v289.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v294 = (((v29.wrapping_add(v289) as u64)) as *const u8).read_unaligned();
									if ((((v294 as u32)) == 1u32)) {
										v310 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v310 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									} else {
										v317 = v16.wrapping_add((((v292 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v317 as u64)) as *mut i32).write_unaligned(((v241 as i32)));
										v298 = v173;
										break 'b40;
									}
								}
							}
							'b58: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v300 = (fp as u64).wrapping_add(25344);
								v302 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v302 as u64) as *const u8, (v300 as u64) as *mut u8, 4);
								v304 = v182.wrapping_add(1u32);
								if ((v304 < v158)) {
									v321 = (((v300 as u64)) as *const i16).read_unaligned();
									if ((((v321 as i32)) >= (0i64 as i32))) {
										v326 = (fp as u64).wrapping_add(26112);
										v329 = v157.wrapping_add((((v304 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v329 as u64) as *const u8, (v326 as u64) as *mut u8, 8);
										v331 = (((v300 as u64)) as *const i16).read_unaligned();
										v332 = (v331 as u32);
										v333 = (fp as u64).wrapping_add(26116);
										v334 = (((v333 as u64)) as *const u32).read_unaligned();
										if ((v332 < v334)) {
											v341 = (((v326 as u64)) as *const u32).read_unaligned();
											v342 = (((v300 as u64)) as *const i16).read_unaligned();
											v344 = v341.wrapping_add(((v342 as u32)));
											v347 = v12.wrapping_add((((v344 as u64)).wrapping_mul(40u64)));
											v348 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v347 as u64) as *const u8, (v348 as u64) as *mut u8, 40);
											v350 = (fp as u64).wrapping_add(28192);
											v351 = (((v350 as u64)) as *const u32).read_unaligned();
											if ((v351 == 0u32)) {
												(v338, v339) = (false, v344);
												break 'b58;
											} else {
												v356 = (fp as u64).wrapping_add(28164);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) < (0i64 as i32))) {
													(v338, v339) = (false, v344);
													break 'b58;
												} else {
													v362 = (fp as u64).wrapping_add(28166);
													v363 = (((v362 as u64)) as *const i16).read_unaligned();
													if ((((v363 as i32)) < (0i64 as i32))) {
														(v338, v339) = (false, v344);
														break 'b58;
													} else {
														v368 = any(&v6);
														if v368 {
															v370 = (fp as u64).wrapping_add(28176);
															v371 = (((v370 as u64)) as *const i32).read_unaligned();
															v372 = (fp as u64).wrapping_add(28188);
															v373 = (((v372 as u64)) as *const i32).read_unaligned();
															if ((v371.wrapping_add(v373) == (0i64 as i32))) {
																(v338, v339) = (false, v344);
																break 'b58;
															} else {
																if v368 {
																	v380 = (fp as u64).wrapping_add(28168);
																	v381 = (((v380 as u64)) as *const i32).read_unaligned();
																	v382 = (fp as u64).wrapping_add(28180);
																	v383 = (((v382 as u64)) as *const i32).read_unaligned();
																	if ((v381.wrapping_add(v383) == (0i64 as i32))) {
																		(v338, v339) = (false, v344);
																		break 'b58;
																	} else {
																		v389 = (fp as u64).wrapping_add(28172);
																		v390 = (((v389 as u64)) as *const i32).read_unaligned();
																		v391 = (fp as u64).wrapping_add(28184);
																		v392 = (((v391 as u64)) as *const i32).read_unaligned();
																		if ((v390.wrapping_add(v392) == (0i64 as i32))) {
																			(v338, v339) = (false, v344);
																			break 'b58;
																		} else {
																			(v338, v339) = (true, v344);
																			break 'b58;
																		}
																	}
																} else {
																	(v338, v339) = (v44, v344);
																	break 'b58;
																}
															}
														} else {
															(v338, v339) = (v44, v344);
															break 'b58;
														}
													}
												}
											}
										} else {
											(v338, v339) = (false, 0u32);
											break 'b58;
										}
									} else {
										(v338, v339) = (false, 0u32);
										break 'b58;
									}
								} else {
									(v338, v339) = (false, 0u32);
									break 'b58;
								}
							}
							if v338 {
								v398 = (v170 as u64);
								v399 = v398.wrapping_mul(4u64);
								(((v26.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(v339);
								(((v27.wrapping_add(v399) as u64)) as *mut u32).write_unaligned(0u32);
								v404 = v28.wrapping_add(v398);
								(((v404 as u64)) as *mut u8).write_unaligned(((v304 as u8)));
								(((v29.wrapping_add(v398) as u64)) as *mut u8).write_unaligned(0u8);
								v409 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v409, v235, v236, v298, v174);
								break 'b27;
							} else {
								v411 = v174.wrapping_add(1u32);
								v412 = (((v107 as u64)) as *const u32).read_unaligned();
								v413 = v412.wrapping_add(v174);
								v414 = (fp as u64).wrapping_add(21256);
								v415 = (((v414 as u64)) as *const i32).read_unaligned();
								v417 = (((v415 as f32)) * f32::from_bits(813694976u32));
								v418 = (fp as u64).wrapping_add(21260);
								v419 = (((v418 as u64)) as *const i32).read_unaligned();
								v421 = (((v419 as f32)) * f32::from_bits(813694976u32));
								v422 = (v417 + v421);
								v423 = v413.wrapping_mul(2u32);
								v426 = v17.wrapping_add((((v423 as u64)).wrapping_mul(4u64)));
								(((v426 as u64)) as *mut f32).write_unaligned(((v417 / v422)));
								v432 = v17.wrapping_add((((v423.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v432 as u64)) as *mut f32).write_unaligned(((v421 / v422)));
								v435 = v257.wrapping_add(8u64);
								(((v435 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v235, v236, v298, v411);
								break 'b27;
							}
						} else {
							if ((v185 == 1u32)) {
								'b34: {
									v442 = (fp as u64).wrapping_add(21248);
									v443 = (v179 as u64);
									v445 = v12.wrapping_add(v443.wrapping_mul(40u64));
									core::ptr::copy((v445 as u64) as *const u8, (v442 as u64) as *mut u8, 40);
									v448 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v450 = (fp as u64).wrapping_add(24576);
									v452 = v14.wrapping_add(v443.wrapping_mul(4u64));
									core::ptr::copy((v452 as u64) as *const u8, (v450 as u64) as *mut u8, 4);
									v454 = v182.wrapping_add(1u32);
									if ((v454 < v158)) {
										v458 = (fp as u64).wrapping_add(24578);
										v459 = (((v458 as u64)) as *const i16).read_unaligned();
										if ((((v459 as i32)) >= (0i64 as i32))) {
											v464 = (fp as u64).wrapping_add(25344);
											v467 = v157.wrapping_add((((v454 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v467 as u64) as *const u8, (v464 as u64) as *mut u8, 8);
											v469 = (((v458 as u64)) as *const i16).read_unaligned();
											v470 = (v469 as u32);
											v471 = (fp as u64).wrapping_add(25348);
											v472 = (((v471 as u64)) as *const u32).read_unaligned();
											if ((v470 < v472)) {
												v479 = (((v464 as u64)) as *const u32).read_unaligned();
												v480 = (((v458 as u64)) as *const i16).read_unaligned();
												v482 = v479.wrapping_add(((v480 as u32)));
												v485 = v12.wrapping_add((((v482 as u64)).wrapping_mul(40u64)));
												v486 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v485 as u64) as *const u8, (v486 as u64) as *mut u8, 40);
												v488 = (fp as u64).wrapping_add(28192);
												v489 = (((v488 as u64)) as *const u32).read_unaligned();
												if ((v489 == 0u32)) {
													(v476, v477) = (false, v482);
													break 'b34;
												} else {
													v494 = (fp as u64).wrapping_add(28164);
													v495 = (((v494 as u64)) as *const i16).read_unaligned();
													if ((((v495 as i32)) < (0i64 as i32))) {
														(v476, v477) = (false, v482);
														break 'b34;
													} else {
														v500 = (fp as u64).wrapping_add(28166);
														v501 = (((v500 as u64)) as *const i16).read_unaligned();
														if ((((v501 as i32)) < (0i64 as i32))) {
															(v476, v477) = (false, v482);
															break 'b34;
														} else {
															v506 = (fp as u64).wrapping_add(28176);
															v507 = (((v506 as u64)) as *const i32).read_unaligned();
															v508 = (fp as u64).wrapping_add(28188);
															v509 = (((v508 as u64)) as *const i32).read_unaligned();
															if ((v507.wrapping_add(v509) == (0i64 as i32))) {
																(v476, v477) = (false, v482);
																break 'b34;
															} else {
																v514 = (fp as u64).wrapping_add(28168);
																v515 = (((v514 as u64)) as *const i32).read_unaligned();
																v516 = (fp as u64).wrapping_add(28180);
																v517 = (((v516 as u64)) as *const i32).read_unaligned();
																if ((v515.wrapping_add(v517) == (0i64 as i32))) {
																	(v476, v477) = (false, v482);
																	break 'b34;
																} else {
																	v522 = (fp as u64).wrapping_add(28172);
																	v523 = (((v522 as u64)) as *const i32).read_unaligned();
																	v524 = (fp as u64).wrapping_add(28184);
																	v525 = (((v524 as u64)) as *const i32).read_unaligned();
																	if ((v523.wrapping_add(v525) == (0i64 as i32))) {
																		(v476, v477) = (false, v482);
																		break 'b34;
																	} else {
																		(v476, v477) = (true, v482);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v476, v477) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v476, v477) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v476, v477) = (false, 0u32);
										break 'b34;
									}
								}
								if v476 {
									v531 = (v170 as u64);
									v532 = v531.wrapping_mul(4u64);
									(((v26.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(v477);
									(((v27.wrapping_add(v532) as u64)) as *mut u32).write_unaligned(0u32);
									v537 = v28.wrapping_add(v531);
									(((v537 as u64)) as *mut u8).write_unaligned(((v454 as u8)));
									(((v29.wrapping_add(v531) as u64)) as *mut u8).write_unaligned(0u8);
									v542 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v542, v171, v172, v173, v174);
									break 'b27;
								} else {
									v544 = v174.wrapping_add(1u32);
									v545 = (((v107 as u64)) as *const u32).read_unaligned();
									v546 = v545.wrapping_add(v174);
									v547 = (fp as u64).wrapping_add(21268);
									v548 = (((v547 as u64)) as *const i32).read_unaligned();
									v550 = (((v548 as f32)) * f32::from_bits(813694976u32));
									v551 = (fp as u64).wrapping_add(21272);
									v552 = (((v551 as u64)) as *const i32).read_unaligned();
									v554 = (((v552 as f32)) * f32::from_bits(813694976u32));
									v555 = (v550 + v554);
									v556 = v546.wrapping_mul(2u32);
									v559 = v17.wrapping_add((((v556 as u64)).wrapping_mul(4u64)));
									(((v559 as u64)) as *mut f32).write_unaligned(((v550 / v555)));
									v565 = v17.wrapping_add((((v556.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v565 as u64)) as *mut f32).write_unaligned(((v554 / v555)));
									v571 = v16.wrapping_add((((v448 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v571 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v544);
									break 'b27;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b27;
							}
						}
					}
					'b49: {
						v223 = any(&v6);
						if v223 {
							if ((v218 > 0u32)) {
								(v170, v171, v172, v173, v174) = (v218, v219, v220, v221, v222);
								continue 'l16;
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					(((v87.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v221);
					return;
				}
			}
		}
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
pub(super) unsafe fn i94524c0db8f244de(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v5: R<4>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<4>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v69: R<8>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: bool;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v87: u32;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v101: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v119: R<4>;
	let mut v122: R<4>;
	let mut v124: u32;
	'b5: {
		v5 = k;
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 4]);
		v21 = (((v6 as u64)) as *const u32).read_unaligned();
		v23 = (((v6.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v6.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0)) {
			v28 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v32 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 >= v32)) {
				return;
			} else {
				v37 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v42 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v37 >= v42)) {
					return;
				} else {
					v46 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v51 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v46 >= v51)) {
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
	v56 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = cge_r(v56, splat(v23.wrapping_mul(v25) as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b16: {
			v64 = { let w0 = words4(v56); let w1 = words4(splat(v25 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v61); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
			v66 = mul_r(({ let w0 = words4(v56); let w1 = words4(splat(v25 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v61); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) }), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
			v71 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v61, v66), 4);
			v73 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u8, ix_on(v61, v66), 4);
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = { let w0 = words4(v80); let w1 = words4(v71); let mut _o = [0u32; 16]; let mut _m = bits(&v76); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
				if v77 {
					(v86, v87, v88, v89) = (v76, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v90 = add_r(v81, splat(v87 as u32));
							v91 = cge_r(v90, splat(v21 as u32));
							v92 = mul_r(v90, v71);
							v96 = orr_r(v91, cge_r(v92, add_r(v80, splat(32u32 as u32))));
							v97 = and_r(v86, v96);
							v98 = orr_r(v88, v97);
							v99 = bic_r(v86, v98);
							v100 = bic_r(v99, v60);
							v101 = any(&v100);
							if v101 {
								v105 = v92;
								v107 = sub_r(v105, v80);
								v108 = ife5de00772a740f1(cx, fp.wrapping_add(11264), v100[0], v100[1], v100[2], v100[3], v69[0], v69[1], v69[2], v69[3], v69[4], v69[5], v69[6], v69[7], v90[0], v90[1], v90[2], v90[3]);
								v110 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v111 = bic_r(v100, v110);
								v113 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) };
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 4]), v107).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), v113)), v89);
								v122 = v119;
								break 'b22;
							} else {
								v122 = v89;
								break 'b22;
							}
						}
						if v101 {
							v124 = v87.wrapping_add(1u32);
							if v101 {
								if ((v124 < 34u32)) {
									(v86, v87, v88, v89) = (v100, v124, v98, v122);
									continue 'l17;
								} else {
									v84 = v122;
									break 'b16;
								}
							} else {
								v84 = v122;
								break 'b16;
							}
						} else {
							v84 = v122;
							break 'b16;
						}
					}
				} else {
					v84 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v62 {
			stj_u32(v61, v84, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(514, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i94c093e694c73778(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v121: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: bool;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v19: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v520: R<4>;
	let mut v521: bool;
	let mut v523: R<4>;
	let mut v528: R<4>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v537: u32;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v557: R<4>;
	let mut v562: R<4>;
	let mut v542: R<4>;
	let mut v546: R<4>;
	let mut v547: R<4>;
	let mut v548: R<4>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v573: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 4]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(576) as *const u32).read_unaligned();
	v110 = (st.add(592) as *const u32).read_unaligned();
	v112 = (st.add(608) as *const R<4>).read_unaligned();
	v113 = (st.add(672) as *const R<4>).read_unaligned();
	v121 = (st.add(736) as *const R<4>).read_unaligned();
	v126 = (st.add(800) as *const R<4>).read_unaligned();
	v127 = (st.add(864) as *const R<4>).read_unaligned();
	v128 = (st.add(928) as *const bool).read_unaligned();
	v134 = (st.add(944) as *const R<4>).read_unaligned();
	v135 = (st.add(1008) as *const R<4>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v523 = mul_r(splat(2u32 as u32), v121);
			{ let i = words4(v523); stj_u32(v127, v134, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v528 = add_r(v523, splat(1u32 as u32));
			{ let i = words4(v528); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v520 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v521 = any(&v520);
		if v521 {
			'b11: {
				if v521 {
					if ((0u32 < v73)) {
						(v537, v538, v539) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v542 = mul_r(splat(2u32 as u32), add_r(splat(v537.wrapping_mul(v110) as u32), v112));
							v546 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v520, v542), 4);
							v547 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v538.0[r], v546.0[r]); r += 1; } R(_o) };
							v548 = add_r(v542, splat(1u32 as u32));
							v552 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v520, v548), 4);
							v553 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfaddq_f32_bits(v539.0[r], v552.0[r]); r += 1; } R(_o) };
							if v521 {
								v573 = v537.wrapping_add(1u32);
								if v521 {
									if ((v573 < v73)) {
										(v537, v538, v539) = (v573, v547, v553);
										continue 'l12;
									} else {
										(v555, v556) = (v547, v553);
										break 'b11;
									}
								} else {
									(v555, v556) = (v547, v553);
									break 'b11;
								}
							} else {
								(v555, v556) = (v547, v553);
								break 'b11;
							}
						}
					} else {
						(v555, v556) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v555, v556) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v557 = mul_r(splat(2u32 as u32), v121);
			{ let i = words4(v557); stj_u32(v520, v555, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v562 = add_r(v557, splat(1u32 as u32));
			{ let i = words4(v562); stj_u32(v520, v556, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `copyContinuationBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i94f9c9c00d996df9(cx: Cx, k: R<4>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<4>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v58: R<4>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: bool;
	let mut v87: R<4>;
	let mut v89: R<8>;
	let mut v90: R<8>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: bool;
	let mut v101: R<4>;
	let mut v102: R<8>;
	let mut v103: R<8>;
	let mut v104: R<8>;
	let mut v107: R<8>;
	let mut v108: R<8>;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u32).read_unaligned();
		v21 = (((v1 as u64)) as *const u32).read_unaligned();
		v23 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0)) {
			v30 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v34 = (((v9.wrapping_add((((v10 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v30 >= v34)) {
				return;
			} else {
				v39 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v44 = (((v9.wrapping_add((((v10.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v39 >= v44)) {
					return;
				} else {
					v48 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v53 = (((v9.wrapping_add((((v10.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 >= v53)) {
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
	v58 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = ((if (1u32 as usize) == 0 { cx.lid0 } else { 0u32 }).wrapping_add(if (1u32 as usize) < 3 { cx.l.group[1u32 as usize].wrapping_mul(cx.l.block[1u32 as usize]) } else { 0 })) as u32;
	if ((v59 >= v21)) {
		return;
	} else {
		v65 = v2.wrapping_add((((v59 as u64)).wrapping_mul(28u64)));
		v67 = (((v65.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v67 == 0u32)) {
			return;
		} else {
			'b18: {
				v72 = (((v65.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v72 != 1u32)) {
					v75 = (((v65 as u64)) as *const u32).read_unaligned();
					if ((v75 >= v27)) {
						return;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			'b21: {
				v82 = clt_r(v58, splat(v23 as u32));
				v83 = and_r(v0, v82);
				v84 = any(&v83);
				if v84 {
					v87 = add_r(splat(v59.wrapping_mul(v23) as u32), v58);
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64));
					v90 = add64(splat64(v6 as u64), v89);
					cpy(at(0u64.wrapping_add((v6 as u64)), v87, 2), at(0u64.wrapping_add((v3 as u64)), v87, 2), &v83, 2);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			v96 = clt_r(v58, splat(v67 as u32));
			v97 = and_r(v0, v96);
			v98 = any(&v97);
			if v98 {
				v101 = add_r(splat(v59.wrapping_mul(v25) as u32), v58);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 4]));
				v103 = mul64(v102, splat64(12u64 as u64));
				v104 = add64(splat64(v7 as u64), v103);
				cpy(at(0u64.wrapping_add((v7 as u64)), v101, 12), at(0u64.wrapping_add((v4 as u64)), v101, 12), &v97, 12);
				v107 = mul64(v102, splat64(4u64 as u64));
				v108 = add64(splat64(v8 as u64), v107);
				cpy(at(0u64.wrapping_add((v8 as u64)), v101, 4), at(0u64.wrapping_add((v5 as u64)), v101, 4), &v97, 4);
				return;
			} else {
				return;
			}
		}
	}
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i9799404990185e48(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<4>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v42: R<4>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v104: u32;
	let mut v105: R<4>;
	let mut v106: u32;
	let mut v107: R<4>;
	let mut v110: u32;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v116: u32;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: u32;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v131: bool;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v503: R<4>;
	let mut v147: R<4>;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v171: R<4>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v222: R<4>;
	let mut v225: R<4>;
	let mut v210: R<4>;
	let mut v214: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: bool;
	let mut v229: R<4>;
	let mut v232: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: bool;
	let mut v298: R<8>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v305: u32;
	let mut v306: R<4>;
	let mut v236: R<4>;
	let mut v239: R<4>;
	let mut v307: bool;
	let mut v321: bool;
	let mut v309: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v326: R<4>;
	let mut v329: R<4>;
	let mut v310: R<4>;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v314: f32;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v319: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: bool;
	let mut v477: R<4>;
	let mut v479: R<4>;
	let mut v480: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v341: R<4>;
	let mut v345: R<4>;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v350: R<4>;
	let mut v354: R<4>;
	let mut v359: R<4>;
	let mut v364: R<4>;
	let mut v369: R<4>;
	let mut v373: R<4>;
	let mut v420: R<4>;
	let mut v375: R<4>;
	let mut v379: R<4>;
	let mut v384: R<4>;
	let mut v389: R<4>;
	let mut v394: R<4>;
	let mut v399: R<4>;
	let mut v404: R<4>;
	let mut v409: R<4>;
	let mut v414: R<4>;
	let mut v418: R<4>;
	let mut v499: R<4>;
	let mut v257: R<4>;
	let mut v260: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v432: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v436: bool;
	let mut v441: R<8>;
	let mut v443: R<4>;
	let mut v444: R<4>;
	let mut v445: R<4>;
	let mut v446: R<4>;
	let mut v451: R<4>;
	let mut v457: R<4>;
	let mut v460: R<4>;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v463: R<4>;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v472: u32;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v276: R<4>;
	let mut v278: R<4>;
	let mut v280: R<4>;
	let mut v282: R<4>;
	'b5: {
		v19 = k;
		v20 = (*cx.argv.add(0) as u64);
		v21 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(15) as *const u32).read_unaligned();
		v42 = R([vdupq_n_u32(0); 4]);
		v65 = (((v20 as u64)) as *const u32).read_unaligned();
		v67 = (((v20.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v20.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v20.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v76 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v80 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v76 >= v80)) {
				return 4294967295;
			} else {
				v85 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v90 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v85 >= v90)) {
					return 4294967295;
				} else {
					v94 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v99 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v94 >= v99)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v104 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v105 = iota(cx.lid0);
		v106 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v107 = and_r(v105, splat(0xffff));
		v110 = ((((v106 as u16)) as u32)).checked_div(v73).unwrap_or(0);
		v111 = v107;
		v112 = { let w0 = words4(v111); let w1 = words4(splat(v110 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
		v113 = { let w0 = words4(v111); let w1 = words4(splat(v110 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words4(v115); let w1 = words4(splat(v116 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v19); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs4(_o) };
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = and_r(v19, v127);
		v129 = any(&v128);
		if v129 {
			'b15: {
				v131 = (v69 <= 8u32);
				if ((0u32 < v69)) {
					v140 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(0u64), v119[0], v119[1], v119[2], v119[3]);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v147 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(32u64), v119[0], v119[1], v119[2], v119[3]);
					v150 = v147;
					break 'b21;
				} else {
					v150 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v154 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(64u64), v119[0], v119[1], v119[2], v119[3]);
					v157 = v154;
					break 'b24;
				} else {
					v157 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v161 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(96u64), v119[0], v119[1], v119[2], v119[3]);
					v164 = v161;
					break 'b27;
				} else {
					v164 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v168 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(128u64), v119[0], v119[1], v119[2], v119[3]);
					v171 = v168;
					break 'b30;
				} else {
					v171 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v175 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(160u64), v119[0], v119[1], v119[2], v119[3]);
					v178 = v175;
					break 'b33;
				} else {
					v178 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v182 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(192u64), v119[0], v119[1], v119[2], v119[3]);
					v185 = v182;
					break 'b36;
				} else {
					v185 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v189 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(224u64), v119[0], v119[1], v119[2], v119[3]);
					v192 = v189;
					break 'b39;
				} else {
					v192 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = orr_r(v143, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v150.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v196 = orr_r(v157, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v164.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v198 = orr_r(v171, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v200 = orr_r(v185, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v222 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(256u64), v119[0], v119[1], v119[2], v119[3]);
							v225 = v222;
							break 'b45;
						} else {
							v225 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v229 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(288u64), v119[0], v119[1], v119[2], v119[3]);
							v232 = v229;
							break 'b51;
						} else {
							v232 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v236 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(320u64), v119[0], v119[1], v119[2], v119[3]);
							v239 = v236;
							break 'b57;
						} else {
							v239 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v243 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(352u64), v119[0], v119[1], v119[2], v119[3]);
							v246 = v243;
							break 'b65;
						} else {
							v246 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v250 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(384u64), v119[0], v119[1], v119[2], v119[3]);
							v253 = v250;
							break 'b74;
						} else {
							v253 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v257 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(416u64), v119[0], v119[1], v119[2], v119[3]);
							v260 = v257;
							break 'b82;
						} else {
							v260 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v264 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(448u64), v119[0], v119[1], v119[2], v119[3]);
							v267 = v264;
							break 'b88;
						} else {
							v267 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v271 = ifea9fe0be2ea660a(cx, fp.wrapping_add(27648), v128[0], v128[1], v128[2], v128[3], v21.wrapping_add(480u64), v119[0], v119[1], v119[2], v119[3]);
							v274 = v271;
							break 'b93;
						} else {
							v274 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v276 = orr_r(v225, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v278 = orr_r(v239, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v246.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v280 = orr_r(v253, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v282 = orr_r(v267, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v274.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					(v206, v207, v208, v209) = (v276, v278, v280, v282);
					break 'b44;
				} else {
					(v206, v207, v208, v209) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v210 = add_r(v117, splat(1u32 as u32));
			v214 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v128, v210), 4);
			v218 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v128, v117), 4);
			v219 = add_r(v218, v113);
			(v284, v285, v286, v287, v288) = (v128, v219, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v289 = any(&v284);
				if v289 {
					v292 = clt_r(v285, v214);
					v293 = and_r(v284, v292);
					v294 = any(&v293);
					if v294 {
						v298 = mul64(cat_w(v285, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
						v300 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v293, v285), 4);
						v301 = v300;
						(v304, v305, v306) = (v293, 0u32, v301);
						'l56: loop {
							'b64: {
								v307 = any(&v304);
								if v307 {
									'b66: {
										v321 = (v305 < v71);
										if v321 {
											v326 = bsl_r(v304, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v321 { u32::MAX } else { 0 }));
											v329 = v326;
											break 'b66;
										} else {
											v329 = splat(if v321 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v330 = v329;
									v331 = and_r(v304, v330);
									v332 = any(&v331);
									if v332 {
										'b81: {
											v336 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v306.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v340 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v331, v336), 4);
											v341 = add_r(v336, splat(1u32 as u32));
											v345 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v331, v341), 4);
											v346 = and_r(v340, splat(65535u32 as u32));
											v347 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v340.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v131 {
												v350 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v354 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v350, splat(0u32 as u32)), splat(1))), v194);
												v359 = orr_r(v354, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v350, splat(1u32 as u32)), splat(1))), v196));
												v364 = orr_r(v359, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v350, splat(2u32 as u32)), splat(1))), v198));
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v350, splat(3u32 as u32)), splat(1))), v200));
												v373 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v369.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v420 = v373;
												break 'b81;
											} else {
												v375 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v379 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(0u32 as u32)), splat(1))), v194);
												v384 = orr_r(v379, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(1u32 as u32)), splat(1))), v196));
												v389 = orr_r(v384, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(2u32 as u32)), splat(1))), v198));
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(3u32 as u32)), splat(1))), v200));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(4u32 as u32)), splat(1))), v206));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(5u32 as u32)), splat(1))), v207));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(6u32 as u32)), splat(1))), v208));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v375, splat(7u32 as u32)), splat(1))), v209));
												v418 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v414.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v420 = v418;
												break 'b81;
											}
										}
										'b87: {
											v421 = ceq_r(v347, splat(1u32 as u32));
											v422 = clt_r(v420, v345);
											v423 = and_r(v421, splat(1));
											v425 = and_r(v423, and_r(v422, splat(1)));
											v426 = ceq_r(v347, splat(0u32 as u32));
											v427 = ceq_r(v420, v345);
											v428 = and_r(v426, splat(1));
											v432 = cne_r(orr_r(v425, and_r(v428, and_r(v427, splat(1)))), R([vdupq_n_u32(0); 4]));
											v434 = ceq_r(v347, splat(2u32 as u32));
											v435 = and_r(v331, v434);
											v436 = any(&v435);
											if v436 {
												v441 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v345, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v443 = and_r(v420, splat(0xffff));
												v444 = clt_r(v443, splat(512u32 as u32));
												v445 = v444;
												v446 = and_r(v435, v445);
												v451 = lda_u32(add64(v441, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v443.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v446);
												v457 = bsl_r(v435, and_r(v444, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v451.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v443, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v432);
												v460 = v457;
												break 'b87;
											} else {
												v460 = v432;
												break 'b87;
											}
										}
										v463 = add_r(v336, sub_r(splat(3u32 as u32), and_r(v460, splat(1))));
										v467 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v331, v463), 4);
										v470 = bsl_r(v331, v467, v306);
										if v332 {
											v472 = v305.wrapping_add(1u32);
											(v304, v305, v306) = (v331, v472, v470);
											continue 'l56;
										} else {
											v309 = v470;
											break 'b64;
										}
									} else {
										v309 = v306;
										break 'b64;
									}
								} else {
									v309 = v306;
									break 'b64;
								}
							}
							'b73: {
								v310 = v309;
								v312 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v310.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v313 = and_r(v293, v312);
								v314 = f32::from_bits(2143289344u32 as u32);
								v315 = bsl_r(v313, splat(v314.to_bits()), v287);
								v316 = bsl_r(v313, splat(v314.to_bits()), v288);
								v317 = orr_r(v286, v313);
								v318 = bic_r(v293, v317);
								v319 = any(&v318);
								if v319 {
									v477 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v310, splat((1i64 as i32) as u32)));
									v479 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v318, v285), 4);
									v480 = mul_r(splat(2u32 as u32), v477);
									v484 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v318, v480), 4);
									v485 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v479.0[r], v484.0[r], v316.0[r]); r += 1; } R(_o) };
									v486 = bsl_r(v318, v485, v316);
									v487 = add_r(v480, splat(1u32 as u32));
									v491 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v318, v487), 4);
									v492 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v479.0[r], v491.0[r], v315.0[r]); r += 1; } R(_o) };
									v493 = bsl_r(v318, v492, v315);
									(v496, v497) = (v493, v486);
									break 'b73;
								} else {
									(v496, v497) = (v315, v316);
									break 'b73;
								}
							}
							if v319 {
								v499 = add_r(v285, splat(v73 as u32));
								(v284, v285, v286, v287, v288) = (v318, v499, v317, v496, v497);
								continue 'l46;
							} else {
								(v135, v136) = (v497, v496);
								break 'b14;
							}
						}
					} else {
						(v135, v136) = (v288, v287);
						break 'b14;
					}
				} else {
					(v135, v136) = (v288, v287);
					break 'b14;
				}
			}
		} else {
			(v135, v136) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v503 = mul_r(splat((2i64 as i32) as u32), v107);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(v503), splat64(4u64 as u64))), v19, v135);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v503, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v19, v136);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(16) as *mut R<4>).write_unaligned(v19);
	(st.add(80) as *mut u32).write_unaligned(v73);
	(st.add(96) as *mut u32).write_unaligned(v110);
	(st.add(112) as *mut R<4>).write_unaligned(v112);
	(st.add(176) as *mut R<4>).write_unaligned(v113);
	(st.add(240) as *mut R<4>).write_unaligned(v121);
	(st.add(304) as *mut R<4>).write_unaligned(v126);
	(st.add(368) as *mut R<4>).write_unaligned(v128);
	(st.add(432) as *mut bool).write_unaligned(v129);
	(st.add(448) as *mut R<4>).write_unaligned(v135);
	(st.add(512) as *mut R<4>).write_unaligned(v136);
	return 1;
}

