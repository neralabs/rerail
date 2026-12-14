//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `updatePartitionNumbersBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i127923b69a6c2566(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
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
	let mut v81: R<1>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<1>;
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
	let mut v150: R<1>;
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
	let mut v652: R<1>;
	let mut v655: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v207: bool;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v211: R<1>;
	let mut v215: R<1>;
	let mut v213: bool;
	let mut v605: R<1>;
	let mut v608: R<1>;
	let mut v660: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u16;
	let mut v219: i32;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: u32;
	let mut v227: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v256: u32;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v281: R<1>;
	let mut v274: u16;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v619: u64;
	let mut v622: u32;
	let mut v623: u32;
	let mut v630: u64;
	let mut v634: R<1>;
	let mut v292: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: u32;
	let mut v290: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: u32;
	let mut v521: u32;
	let mut v522: R<1>;
	let mut v523: R<1>;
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
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v403: R<2>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v554: R<1>;
	let mut v555: u32;
	let mut v557: R<1>;
	let mut v560: R<1>;
	let mut v597: u32;
	let mut v305: R<1>;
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
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<2>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v432: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v574: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v586: R<1>;
	let mut v588: R<2>;
	let mut v589: R<1>;
	let mut v593: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v333: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v474: R<1>;
	let mut v341: bool;
	let mut v483: R<1>;
	let mut v487: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v497: R<1>;
	let mut v504: R<1>;
	let mut v507: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v480: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v359: R<1>;
	let mut v364: R<1>;
	let mut v511: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v389: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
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
					v150 = { let (mut _a, mut _ka) = ([0u32; 16], [0u32; 16]); vst1q_u32(_a.as_mut_ptr(), R([{ let r = 0usize; vshlq_u32(v81.0[r], vdupq_n_s32(-4)) }]).0[0]); vst1q_u32(_ka.as_mut_ptr(), v2.0[0]); splat(if _ka[0] != 0 { _a[0] } else { 0 }) };
					v151 = v92.checked_div(16u32).unwrap_or(0);
					v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
					v154 = (words1(v150)[first(&v2) & 15] as u32);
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
													v199 = add64(splat64(v123 as u64), mul64(cat_w(v192, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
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
																v231 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v227.0[r], v195.0[r]) }]);
																v232 = v231;
																v233 = and_r(v232, splat((2147483647i64 as i32) as u32));
																v234 = add_r(v227, splat(1u32 as u32));
																v238 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v234.0[r], v195.0[r]) }]);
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
																v277 = { let v = words1(v275); let l = words1(splat(((v274 as u32)) as u32)); let b = bits(&v2); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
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
																v294 = (words1(v281)[first(&v2) & 15] as u32);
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
																				v344 = R([{ let r = 0usize; vshlq_u32(v343.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
																				v345 = and_r(v343, splat(31u32 as u32));
																				v349 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v325 as u64))) as *const u32, v344.0[r], v223.0[r]) }]);
																				v350 = R([{ let r = 0usize; vshlq_u32(v349.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v345.0[r], vdupq_n_u32(31))))) }]);
																				v353 = cgt_r(add_r(v345, splat(v327 as u32)), splat(32u32 as u32));
																				v354 = and_r(v223, v353);
																				v355 = add_r(v344, splat(1u32 as u32));
																				v359 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v325 as u64))) as *const u32, v355.0[r], v354.0[r]) }]);
																				v364 = and_r(bsl_r(v354, orr_r(v350, R([{ let r = 0usize; vshlq_u32(v359.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v345).0[r], vdupq_n_u32(31)))) }])), v350), splat(v329 as u32));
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
																						v385 = R([{ let r = 0usize; vshlq_u32(v381.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
																						v389 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v340 as u64))) as *const u32, v385.0[r], v384.0[r]) }]);
																						v396 = and_r(ceq_r(and_r(v382, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v389.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v381, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
																						v372 = v396;
																						break 'b117;
																					} else {
																						v399 = and_r(cne_r(v364, splat(v316 as u32)), splat(1));
																						v372 = v399;
																						break 'b117;
																					}
																				}
																			}
																			v374 = cne_r(v372, R([vdupq_n_u32(0); 1]));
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
																v403 = add64(splat64(v143 as u64), mul64(cat_w(v216, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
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
																		v419 = add64(splat64(v141 as u64), mul64(cat_w(v413, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
																		v421 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v412, v413), 40);
																		v422 = and_r(v421, splat(65535u32 as u32));
																		v423 = R([{ let r = 0usize; vshlq_u32(v421.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]);
																		v425 = mul64(cat_w(v422, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																		v427 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v422.0[r], v412.0[r]) }]);
																		v429 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v422.0[r], v412.0[r]) }]);
																		v432 = add64(splat64(v14 as u64), mul64(cat_w(v429, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v434 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v422.0[r], v412.0[r]) }]);
																		v435 = mul_r(v434, v192);
																		v436 = R([{ let r = 0usize; vshlq_u32(v435.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
																		v437 = and_r(v435, splat(31u32 as u32));
																		v441 = lda_u32(add64(v432, mul64(cat_w(v436, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v412);
																		v442 = R([{ let r = 0usize; vshlq_u32(v441.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v437.0[r], vdupq_n_u32(31))))) }]);
																		v445 = cgt_r(add_r(v437, v434), splat(32u32 as u32));
																		v446 = and_r(v412, v445);
																		v451 = lda_u32(add64(v432, mul64(cat_w(add_r(v436, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v446);
																		v455 = bsl_r(v446, orr_r(v442, R([{ let r = 0usize; vshlq_u32(v451.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v437).0[r], vdupq_n_u32(31)))) }])), v442);
																		v458 = and_r(v455, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v434.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)));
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
																					v487 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v483, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																					v489 = and_r(v458, splat(0xffff));
																					v490 = clt_r(v489, splat(512u32 as u32));
																					v491 = v490;
																					v492 = and_r(v469, v491);
																					v497 = lda_u32(add64(v487, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v489.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v492);
																					v504 = and_r(ceq_r(and_r(v490, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v497.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v489, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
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
																	v476 = cne_r(v474, R([vdupq_n_u32(0); 1]));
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
														stj_u16(v270, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v260.0[r])))) }]), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v191 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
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
																		v554 = { let b = bits(&v540); let x = (v527 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
																		v555 = (words1(v554)[first(&v540) & 15] as u32);
																		v557 = bsl_r(v540, splat(((v555 as i32)) as u32), splat((0i64 as i32) as u32));
																		v560 = v557;
																		break 'b99;
																	} else {
																		v560 = splat((0i64 as i32) as u32);
																		break 'b99;
																	}
																}
																v562 = { let (mut _a, mut _ka) = ([0u32; 16], [0u32; 16]); vst1q_u32(_a.as_mut_ptr(), v560.0[0]); vst1q_u32(_ka.as_mut_ptr(), v2.0[0]); splat(if _ka[0] != 0 { _a[0] } else { 0 }) };
																v563 = v562;
																(v543, v544) = (v563, v189);
																break 'b87;
															}
														}
														v550 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v524 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
														v551 = v550;
														v552 = any(&v523);
														if v552 {
															v567 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v523, v260), 1);
															v568 = v567;
															v569 = v543;
															v571 = add_r(v569, v551);
															v574 = add64(splat64(v133 as u64), mul64(cat_w(v571, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
															{ let i = words1(v571); stj_u32(v523, v192, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															{ let i = words1(v571); stj_u16(v523, v260, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															{ let i = words1(v571); stj_u16(v523, v568, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															v580 = add64(v574, splat64(8u64 as u64));
															v581 = add64(v580, splat64(0u64 as u64));
															v582 = mul_r(splat(2u32 as u32), v192);
															v586 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v582.0[r], v523.0[r]) }]);
															{ let i = words1(v571); stj_u32(v523, v586, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
															v588 = add64(v580, splat64(4u64 as u64));
															v589 = add_r(v582, splat(1u32 as u32));
															v593 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v589.0[r], v523.0[r]) }]);
															{ let i = words1(v571); stj_u32(v523, v593, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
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
											{ let b = bits(&v610); let xs = words1(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v630 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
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

/// `scanFlatTreesKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13a92f5b1f6a6e4e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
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
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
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

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i185a5a007fdb8f88(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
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
	let mut v81: R<1>;
	let mut v71: u32;
	let mut v76: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v90: u32;
	let mut v93: R<1>;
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
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v153: u32;
	let mut v154: u32;
	let mut v157: u32;
	let mut v158: u32;
	let mut v162: u32;
	let mut v159: u32;
	let mut v160: bool;
	let mut v163: bool;
	let mut v175: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v618: bool;
	let mut v621: bool;
	let mut v167: u32;
	let mut v188: u32;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v168: u32;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v203: bool;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u16;
	let mut v209: i32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: u32;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v245: u32;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v630: R<1>;
	let mut v269: R<1>;
	let mut v262: u16;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v279: bool;
	let mut v275: R<1>;
	let mut v276: u32;
	let mut v277: bool;
	let mut v505: R<1>;
	let mut v506: u32;
	let mut v507: u32;
	let mut v508: R<1>;
	let mut v509: u32;
	let mut v510: u32;
	let mut v512: u32;
	let mut v518: u32;
	let mut v281: u32;
	let mut v282: u64;
	let mut v284: u64;
	let mut v285: i32;
	let mut v287: i32;
	let mut v290: bool;
	let mut v522: i32;
	let mut v523: u32;
	let mut v529: R<1>;
	let mut v530: u32;
	let mut v526: R<1>;
	let mut v527: bool;
	let mut v519: u32;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v540: R<1>;
	let mut v541: u32;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v584: bool;
	let mut v292: R<1>;
	let mut v299: u64;
	let mut v301: u32;
	let mut v302: u32;
	let mut v303: u32;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: u32;
	let mut v312: u64;
	let mut v314: u32;
	let mut v316: u32;
	let mut v317: bool;
	let mut v406: R<2>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v412: R<2>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v560: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v572: R<1>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v579: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v586: R<1>;
	let mut v589: R<1>;
	let mut v320: u32;
	let mut v324: u64;
	let mut v327: u64;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v461: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v328: bool;
	let mut v470: R<1>;
	let mut v474: R<2>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v484: R<1>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v346: R<1>;
	let mut v351: R<1>;
	let mut v498: R<1>;
	let mut v599: u64;
	let mut v602: u32;
	let mut v603: u32;
	let mut v610: u64;
	let mut v614: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v376: R<1>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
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
					v150 = { let mut _a = [0u32; 16]; vst1q_u32(_a.as_mut_ptr(), R([{ let r = 0usize; vshlq_u32(v81.0[r], vdupq_n_s32(-4)) }]).0[0]); splat(_a[0]) };
					v151 = v92.checked_div(16u32).unwrap_or(0);
					v153 = v46.wrapping_add(31u32).wrapping_shr(5u32 as u32);
					v154 = (words1(v150)[first(&v2) & 15] as u32);
					if ((v154 < v153)) {
						(v157, v158) = (v154, 0u32);
						'l21: loop {
							'b31: {
								'b29: {
									v159 = (v114 as u32);
									v160 = (v159 != 0u32);
									if v160 {
										v175 = (((v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((((v175.wrapping_shr(((v157 & 31u32)) as u32) & 1u32)) == 0u32)) {
											v167 = v158;
											break 'b31;
										} else {
											(v184, v185, v186) = (0u32, 0u32, v158);
											break 'b29;
										}
									} else {
										(v184, v185, v186) = (0u32, 0u32, v158);
										break 'b29;
									}
								}
								'l29: loop {
									'b38: {
										v188 = v157.wrapping_mul(32u32).wrapping_add(v184);
										v189 = add_r(splat(v188 as u32), v93);
										v190 = clt_r(v189, splat(v46 as u32));
										v191 = v190;
										v192 = bic_r(v2, v191);
										v195 = add64(splat64(v123 as u64), mul64(cat_w(v189, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
										v196 = ld_i16(base_on(&v191, 0u64.wrapping_add((v123 as u64))), ix_on(v191, v189), 2);
										v199 = and_r(bsl_r(v192, splat(0u32 as u32), v196), splat(0xffff));
										if v160 {
											v201 = v199;
											v205 = v201;
											break 'b38;
										} else {
											'b44: {
												v203 = any(&v191);
												if v203 {
													v216 = mul_r(splat(2u32 as u32), v189);
													v220 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v216.0[r], v191.0[r]) }]);
													v221 = v220;
													v222 = and_r(v221, splat((2147483647i64 as i32) as u32));
													v223 = add_r(v216, splat(1u32 as u32));
													v227 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v223.0[r], v191.0[r]) }]);
													v228 = v227;
													v232 = bsl_r(v191, ceq_r(orr_r(v222, and_r(v228, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v190);
													v235 = v232;
													break 'b44;
												} else {
													v235 = v190;
													break 'b44;
												}
											}
											v236 = v235;
											v237 = bic_r(v2, v236);
											v240 = bsl_r(v237, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
											v205 = v240;
											break 'b38;
										}
									}
									'b49: {
										v206 = and_r(v205, splat(0xffff));
										v207 = v206;
										v208 = ((-1i64 as i32) as u16);
										v209 = (v208 as i32);
										v211 = and_r(v190, cne_r(v207, splat(v209 as u32)));
										v212 = v211;
										v213 = bits(&v212) as u32;
										if ((v213 != 0u32)) {
											'b50: {
												v245 = ((((v213 & 0u32.wrapping_sub(v213))).wrapping_sub(1u32)).count_ones() as u32);
												v246 = (v159 == 0u32);
												if v246 {
													v269 = splat(0u32 as u32);
													break 'b50;
												} else {
													v262 = (v245 as u16);
													v263 = v206;
													v265 = { let v = words1(v263); let l = words1(splat(((v262 as u32)) as u32)); let b = bits(&v2); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
													v267 = v265;
													v269 = v267;
													break 'b50;
												}
											}
											'b56: {
												if v246 {
													v279 = v246;
													break 'b56;
												} else {
													v275 = and_r(v211, cne_r(v206, v269));
													v276 = bits(&v275) as u32;
													v277 = (v276 == 0u32);
													v279 = v277;
													break 'b56;
												}
											}
											if v279 {
												'b73: {
													v281 = (words1(v269)[first(&v2) & 15] as u32);
													v282 = (v281 as u64);
													v284 = v143.wrapping_add(v282.wrapping_mul(8u64));
													v285 = (((v284 as u64)) as *const i32).read_unaligned();
													v287 = (((v284.wrapping_add(4u64) as u64)) as *const i32).read_unaligned();
													if ((v285 == (-1i64 as i32))) {
														break 'b73;
													} else {
														if ((v287 == (-1i64 as i32))) {
															break 'b73;
														} else {
															'b88: {
																v299 = v141.wrapping_add(v282.wrapping_mul(40u64));
																v301 = (((v299.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
																v302 = (v301 & 65535u32);
																v303 = v301.wrapping_shr(16u32 as u32);
																v305 = ((v302 as u64)).wrapping_mul(4u64);
																v307 = (((v17.wrapping_add(v305) as u64)) as *const u32).read_unaligned();
																v309 = (((v15.wrapping_add(v305) as u64)) as *const u32).read_unaligned();
																v312 = v14.wrapping_add((((v309 as u64)).wrapping_mul(4u64)));
																v314 = (((v16.wrapping_add(v305) as u64)) as *const u32).read_unaligned();
																v316 = 1u32.wrapping_shl(v314 as u32).wrapping_sub(1u32);
																v317 = (v307 == 2u32);
																if v317 {
																	v320 = (((v299.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																	v324 = v12.wrapping_add((((v320.wrapping_mul(16u32) as u64)).wrapping_mul(4u64)));
																	v327 = v324;
																	break 'b88;
																} else {
																	v327 = v12;
																	break 'b88;
																}
															}
															v328 = any(&v212);
															if v328 {
																'b101: {
																	v330 = mul_r(splat(v314 as u32), v189);
																	v331 = R([{ let r = 0usize; vshlq_u32(v330.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
																	v332 = and_r(v330, splat(31u32 as u32));
																	v336 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v312 as u64))) as *const u32, v331.0[r], v212.0[r]) }]);
																	v337 = R([{ let r = 0usize; vshlq_u32(v336.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v332.0[r], vdupq_n_u32(31))))) }]);
																	v340 = cgt_r(add_r(v332, splat(v314 as u32)), splat(32u32 as u32));
																	v341 = and_r(v212, v340);
																	v342 = add_r(v331, splat(1u32 as u32));
																	v346 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v312 as u64))) as *const u32, v342.0[r], v341.0[r]) }]);
																	v351 = and_r(bsl_r(v341, orr_r(v337, R([{ let r = 0usize; vshlq_u32(v346.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v332).0[r], vdupq_n_u32(31)))) }])), v337), splat(v316 as u32));
																	if ((v307 == 1u32)) {
																		v356 = and_r(cge_r(v351, splat(v303 as u32)), splat(1));
																		v359 = v356;
																		break 'b101;
																	} else {
																		if v317 {
																			v368 = and_r(v351, splat(0xffff));
																			v369 = clt_r(v368, splat(512u32 as u32));
																			v370 = v369;
																			v371 = and_r(v212, v370);
																			v372 = R([{ let r = 0usize; vshlq_u32(v368.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
																			v376 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v327 as u64))) as *const u32, v372.0[r], v371.0[r]) }]);
																			v383 = and_r(ceq_r(and_r(v369, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v376.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v368, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
																			v359 = v383;
																			break 'b101;
																		} else {
																			v386 = and_r(cne_r(v351, splat(v303 as u32)), splat(1));
																			v359 = v386;
																			break 'b101;
																		}
																	}
																}
																v361 = cne_r(v359, R([vdupq_n_u32(0); 1]));
																v362 = bic_r(v212, v361);
																v365 = bsl_r(v212, and_r(bsl_r(v362, splat(v285 as u32), splat(v287 as u32)), splat(0xffff)), v206);
																v249 = v365;
																break 'b49;
															} else {
																v249 = v206;
																break 'b49;
															}
														}
													}
												}
												v292 = bsl_r(v212, splat(v208 as u32), v206);
												v249 = v292;
												break 'b49;
											} else {
												v290 = any(&v212);
												if v290 {
													v390 = add64(splat64(v143 as u64), mul64(cat_w(v206, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
													v391 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v212, v206), 8);
													v393 = ld_u32((0u64.wrapping_add((v143 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v212, v206), 8);
													v394 = ceq_r(v391, splat((-1i64 as i32) as u32));
													v397 = orr_r(v394, ceq_r(v393, splat((-1i64 as i32) as u32)));
													v398 = and_r(v212, v397);
													v399 = bic_r(v212, v397);
													v400 = bsl_r(v398, splat(v208 as u32), v206);
													v401 = any(&v399);
													if v401 {
														'b91: {
															v406 = add64(splat64(v141 as u64), mul64(cat_w(v400, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
															v408 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v399, v400), 40);
															v409 = and_r(v408, splat(65535u32 as u32));
															v410 = R([{ let r = 0usize; vshlq_u32(v408.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]);
															v412 = mul64(cat_w(v409, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
															v414 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v409.0[r], v399.0[r]) }]);
															v416 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v409.0[r], v399.0[r]) }]);
															v419 = add64(splat64(v14 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v421 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v409.0[r], v399.0[r]) }]);
															v422 = mul_r(v421, v189);
															v423 = R([{ let r = 0usize; vshlq_u32(v422.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
															v424 = and_r(v422, splat(31u32 as u32));
															v428 = lda_u32(add64(v419, mul64(cat_w(v423, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v399);
															v429 = R([{ let r = 0usize; vshlq_u32(v428.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v424.0[r], vdupq_n_u32(31))))) }]);
															v432 = cgt_r(add_r(v424, v421), splat(32u32 as u32));
															v433 = and_r(v399, v432);
															v438 = lda_u32(add64(v419, mul64(cat_w(add_r(v423, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v433);
															v442 = bsl_r(v433, orr_r(v429, R([{ let r = 0usize; vshlq_u32(v438.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v424).0[r], vdupq_n_u32(31)))) }])), v429);
															v445 = and_r(v442, sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v421.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32)));
															v447 = ceq_r(v414, splat(1u32 as u32));
															v448 = bic_r(v399, v447);
															v450 = and_r(cge_r(v445, v410), splat(1));
															v451 = any(&v448);
															if v451 {
																'b96: {
																	v455 = ceq_r(v414, splat(2u32 as u32));
																	v456 = and_r(v448, v455);
																	v457 = bic_r(v448, v455);
																	v458 = any(&v456);
																	if v458 {
																		v470 = ld_u32((0u64.wrapping_add((v141 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v456, v400), 40);
																		v474 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v470, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v476 = and_r(v445, splat(0xffff));
																		v477 = clt_r(v476, splat(512u32 as u32));
																		v478 = v477;
																		v479 = and_r(v456, v478);
																		v484 = lda_u32(add64(v474, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v476.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v479);
																		v491 = and_r(ceq_r(and_r(v477, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v484.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v476, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
																		v494 = v491;
																		break 'b96;
																	} else {
																		v494 = splat(v38 as u32);
																		break 'b96;
																	}
																}
																v498 = bsl_r(v448, bsl_r(v457, and_r(cne_r(v445, v410), splat(1)), v494), v450);
																v461 = v498;
																break 'b91;
															} else {
																v461 = v450;
																break 'b91;
															}
														}
														v463 = cne_r(v461, R([vdupq_n_u32(0); 1]));
														v464 = bic_r(v399, v463);
														v467 = bsl_r(v399, and_r(bsl_r(v464, v391, v393), splat(0xffff)), v400);
														v249 = v467;
														break 'b49;
													} else {
														v249 = v400;
														break 'b49;
													}
												} else {
													v249 = v206;
													break 'b49;
												}
											}
										} else {
											v249 = v206;
											break 'b49;
										}
									}
									'b55: {
										v250 = v249;
										v252 = and_r(v190, cne_r(v250, v207));
										v253 = cne_r(v250, splat(v209 as u32));
										v254 = and_r(v252, v253);
										v258 = and_r(v190, cne_r(v250, v199));
										v259 = any(&v258);
										if v259 {
											stj_u16(v258, R([{ let r = 0usize; vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v249.0[r])))) }]), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(((((v188 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
											break 'b55;
										} else {
											break 'b55;
										}
									}
									'b63: {
										v505 = and_r(v190, v253);
										v506 = bits(&v505) as u32;
										v507 = (v185 | v506);
										v508 = v254;
										v509 = bits(&v508) as u32;
										v510 = (v509.count_ones() as u32);
										v512 = (((v510 as u16)) as u32);
										if ((v512 != 0u32)) {
											'b68: {
												if ((v151 == 1u32)) {
													v522 = (v186 as i32);
													v523 = v186.wrapping_add(v512);
													(v529, v530) = (splat(v522 as u32), v523);
													break 'b68;
												} else {
													'b80: {
														v526 = ceq_r(v93, splat(0u32 as u32));
														v527 = any(&v526);
														if v527 {
															v540 = { let b = bits(&v526); let x = (v512 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
															v541 = (words1(v540)[first(&v526) & 15] as u32);
															v543 = bsl_r(v526, splat(((v541 as i32)) as u32), splat((0i64 as i32) as u32));
															v546 = v543;
															break 'b80;
														} else {
															v546 = splat((0i64 as i32) as u32);
															break 'b80;
														}
													}
													v548 = { let mut _a = [0u32; 16]; vst1q_u32(_a.as_mut_ptr(), v546.0[0]); splat(_a[0]) };
													v549 = v548;
													(v529, v530) = (v549, v186);
													break 'b68;
												}
											}
											v536 = R([{ let r = 0usize; vpopcntq_u32(and_r(splat(v509 as u32), sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v93, splat(0xffff)).0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32))).0[r]) }]);
											v537 = v536;
											v538 = any(&v508);
											if v538 {
												v553 = ld_u8((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v508, v249), 1);
												v554 = v553;
												v555 = v529;
												v557 = add_r(v555, v537);
												v560 = add64(splat64(v133 as u64), mul64(cat_w(v557, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
												{ let i = words1(v557); stj_u32(v508, v189, |j| ((0u64.wrapping_add((v133 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												{ let i = words1(v557); stj_u16(v508, v249, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												{ let i = words1(v557); stj_u16(v508, v554, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v566 = add64(v560, splat64(8u64 as u64));
												v567 = add64(v566, splat64(0u64 as u64));
												v568 = mul_r(splat(2u32 as u32), v189);
												v572 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v568.0[r], v508.0[r]) }]);
												{ let i = words1(v557); stj_u32(v508, v572, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v574 = add64(v566, splat64(4u64 as u64));
												v575 = add_r(v568, splat(1u32 as u32));
												v579 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v148 as u64))) as *const u32, v575.0[r], v508.0[r]) }]);
												{ let i = words1(v557); stj_u32(v508, v579, |j| ((0u64.wrapping_add((v133 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
												v518 = v530;
												break 'b63;
											} else {
												v518 = v530;
												break 'b63;
											}
										} else {
											v518 = v186;
											break 'b63;
										}
									}
									v519 = v184.wrapping_add(16u32);
									if ((v519 < 32u32)) {
										(v184, v185, v186) = (v519, v507, v518);
										continue 'l29;
									} else {
										'b87: {
											v584 = (v507 == 0u32);
											if v584 {
												v586 = ceq_r(v93, splat(0u32 as u32));
												v589 = v586;
												break 'b87;
											} else {
												v589 = splat(if v584 { u32::MAX } else { 0 });
												break 'b87;
											}
										}
										v590 = v589;
										v591 = any(&v590);
										if v591 {
											if ((v151 == 1u32)) {
												v599 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
												v602 = (!1u32.wrapping_shl(((v157 & 31u32)) as u32));
												v603 = (((v599 as u64)) as *const u32).read_unaligned();
												(((v599 as u64)) as *mut u32).write_unaligned(((v603 & v602)));
												v167 = v518;
												break 'b31;
											} else {
												v610 = v127.wrapping_add((((v157.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
												{ let b = bits(&v590); let xs = words1(splat(((!1u32.wrapping_shl(((v157 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r & x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v610 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
												v167 = v518;
												break 'b31;
											}
										} else {
											v167 = v518;
											break 'b31;
										}
									}
								}
							}
							v168 = v157.wrapping_add(v151);
							if ((v168 < v153)) {
								(v157, v158) = (v168, v167);
								continue 'l21;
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
				'b30: {
					v163 = (v151 == 1u32);
					if v163 {
						v618 = (v162 != 0u32);
						v621 = v618;
						break 'b30;
					} else {
						v621 = v163;
						break 'b30;
					}
				}
				'b41: {
					if v621 {
						v623 = ceq_r(v93, splat(0u32 as u32));
						v626 = v623;
						break 'b41;
					} else {
						v626 = splat(if v621 { u32::MAX } else { 0 });
						break 'b41;
					}
				}
				v627 = v626;
				v628 = any(&v627);
				if v628 {
					{ let b = bits(&v627); if b != 0 { let x = (v162 as u32); let _ = AtomicU32::from_ptr((v129 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
					return;
				} else {
					return;
				}
			}
		}
	}
}

