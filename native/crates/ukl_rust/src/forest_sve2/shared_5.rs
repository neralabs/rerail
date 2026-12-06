//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i91215fe38a226f38(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<2>;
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
	let mut v41: R<2>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v103: u32;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v354: R<2>;
	let mut v358: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v374: bool;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v593: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v383: R<4>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v391: bool;
	let mut v596: u32;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v406: bool;
	let mut v393: R<2>;
	let mut v600: u16;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: u32;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v631: R<2>;
	let mut v636: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: f32;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v623: u32;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v570: R<4>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v419: R<2>;
	let mut v421: R<4>;
	let mut v423: R<4>;
	let mut v424: u64;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v437: R<2>;
	let mut v441: R<2>;
	let mut v446: R<2>;
	let mut v451: R<2>;
	let mut v456: R<2>;
	let mut v460: R<2>;
	let mut v507: R<2>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v471: R<2>;
	let mut v476: R<2>;
	let mut v481: R<2>;
	let mut v486: R<2>;
	let mut v491: R<2>;
	let mut v496: R<2>;
	let mut v501: R<2>;
	let mut v505: R<2>;
	let mut v590: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v528: R<4>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v538: R<2>;
	let mut v544: R<2>;
	let mut v547: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: bool;
	let mut v559: u32;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	'b5: {
		v20 = R([vdupq_n_u32(u32::MAX); 2]);
		v21 = (*cx.argv.add(0) as u64);
		v22 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v41 = R([vdupq_n_u32(0); 2]);
		v64 = (((v21 as u64)) as *const u32).read_unaligned();
		v66 = (((v21.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v21.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v70 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v21.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v75 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v79 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v75 >= v79)) {
				return;
			} else {
				v84 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v89 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v84 >= v89)) {
					return;
				} else {
					v93 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v98 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v93 >= v98)) {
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
		v103 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v104 = iota(cx.lid0);
		v105 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v106 = and_r(v104, splat(0xffff));
		v109 = ((((v105 as u16)) as u32)).checked_div(v72).unwrap_or(0);
		v110 = v106;
		v111 = { let w0 = words2(v110); let w1 = words2(splat(v109 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v112 = { let w0 = words2(v110); let w1 = words2(splat(v109 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = { let w0 = words2(v114); let w1 = words2(splat(v117 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v120 = sub_r(v114, mul_r(v118, splat(v117 as u32)));
		v121 = clt_r(v114, splat(v64 as u32));
		v123 = and_r(v121, clt_r(v120, splat(v116 as u32)));
		v124 = (v72 == 1u32);
		if v124 {
			v126 = ceq_r(v123, R([vdupq_n_u32(0); 2]));
			v129 = v126;
			break 'b12;
		} else {
			v129 = splat(if v124 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v130 = v129;
	v131 = bic_r(v20, v130);
	v132 = any(&v131);
	if v132 {
		'b19: {
			v135 = add_r(mul_r(v120, splat(v66 as u32)), v118);
			v136 = (v68 <= 8u32);
			v139 = and_r(v123, ceq_r(v112, splat(0u32 as u32)));
			v140 = and_r(v131, v139);
			v141 = any(&v140);
			if v141 {
				'b20: {
					if ((0u32 < v68)) {
						v158 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(0u64), v120);
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v165 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(32u64), v120);
						v168 = v165;
						break 'b28;
					} else {
						v168 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					if ((2u32 < v68)) {
						v172 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(64u64), v120);
						v175 = v172;
						break 'b35;
					} else {
						v175 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					if ((3u32 < v68)) {
						v179 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(96u64), v120);
						v182 = v179;
						break 'b46;
					} else {
						v182 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					if ((4u32 < v68)) {
						v186 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(128u64), v120);
						v189 = v186;
						break 'b58;
					} else {
						v189 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v193 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(160u64), v120);
						v196 = v193;
						break 'b71;
					} else {
						v196 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v200 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(192u64), v120);
						v203 = v200;
						break 'b83;
					} else {
						v203 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v207 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(224u64), v120);
						v210 = v207;
						break 'b89;
					} else {
						v210 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v213 = bsl_r(v140, orr_r(v161, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v168.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v216 = bsl_r(v140, orr_r(v175, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v182.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v219 = bsl_r(v140, orr_r(v189, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v196.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v222 = bsl_r(v140, orr_r(v203, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v210.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v136)) {
					'b97: {
						if ((8u32 < v68)) {
							v229 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(256u64), v120);
							v232 = v229;
							break 'b97;
						} else {
							v232 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						if ((9u32 < v68)) {
							v236 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(288u64), v120);
							v239 = v236;
							break 'b100;
						} else {
							v239 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v243 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(320u64), v120);
							v246 = v243;
							break 'b103;
						} else {
							v246 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v250 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(352u64), v120);
							v253 = v250;
							break 'b106;
						} else {
							v253 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v257 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(384u64), v120);
							v260 = v257;
							break 'b109;
						} else {
							v260 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v264 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(416u64), v120);
							v267 = v264;
							break 'b112;
						} else {
							v267 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v271 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(448u64), v120);
							v274 = v271;
							break 'b115;
						} else {
							v274 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v278 = ic6702da500ffd8e0(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(480u64), v120);
							v281 = v278;
							break 'b118;
						} else {
							v281 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v284 = bsl_r(v140, orr_r(v232, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v239.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v287 = bsl_r(v140, orr_r(v246, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v253.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v290 = bsl_r(v140, orr_r(v260, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v267.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v293 = bsl_r(v140, orr_r(v274, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v213, v216, v219, v222, v284, v287, v290, v293);
					break 'b19;
				} else {
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v213, v216, v219, v222, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v147, v148, v149, v150, v151, v152, v153, v154) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v295 = v147;
				v296 = and_r(v111, splat(0xffff));
				v297 = v295;
				v298 = v296;
				v299 = { let v = words2(v297); let l = words2(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v301 = v299;
				v304 = { let v = words2(v148); let l = words2(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v306 = v304;
				v309 = { let v = words2(v149); let l = words2(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v311 = v309;
				v314 = { let v = words2(v150); let l = words2(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v316 = v314;
				if ((!v136)) {
					v334 = { let v = words2(v151); let l = words2(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v336 = v334;
					v339 = { let v = words2(v152); let l = words2(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v341 = v339;
					v344 = { let v = words2(v153); let l = words2(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v346 = v344;
					v349 = { let v = words2(v154); let l = words2(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v351 = v349;
					(v320, v321, v322, v323, v324, v325, v326, v327) = (v301, v306, v311, v316, v336, v341, v346, v351);
					break 'b27;
				} else {
					(v320, v321, v322, v323, v324, v325, v326, v327) = (v301, v306, v311, v316, v151, v152, v153, v154);
					break 'b27;
				}
			} else {
				(v320, v321, v322, v323, v324, v325, v326, v327) = (v147, v148, v149, v150, v151, v152, v153, v154);
				break 'b27;
			}
		}
		'b34: {
			v328 = v123;
			v329 = and_r(v131, v328);
			v330 = any(&v329);
			if v330 {
				v354 = add_r(v118, splat(1u32 as u32));
				v358 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v354.0[r], v329.0[r])));
				v362 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v329.0[r])));
				v363 = add_r(v362, v112);
				(v369, v370, v371, v372, v373) = (v329, v363, v41, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l33: loop {
					v374 = any(&v369);
					if v374 {
						v377 = clt_r(v370, v358);
						v378 = and_r(v369, v377);
						v379 = any(&v378);
						if v379 {
							v383 = mul64(cat_w(v370, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v385 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v370.0[r], v378.0[r])));
							(v388, v389, v390) = (v378, 0u32, v385);
							'l47: loop {
								'b61: {
									v391 = any(&v388);
									if v391 {
										'b66: {
											v406 = (v389 < v70);
											if v406 {
												v410 = bsl_r(v388, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v390.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v406 { u32::MAX } else { 0 }));
												v413 = v410;
												break 'b66;
											} else {
												v413 = splat(if v406 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v414 = v413;
										v415 = and_r(v388, v414);
										v416 = any(&v415);
										if v416 {
											'b84: {
												v419 = mul_r(v390, splat(2u32 as u32));
												v421 = mul64(cat_w(v419, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
												v423 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v415, v419), 8);
												v424 = v27.wrapping_add(8u64);
												v426 = ld_u64((0u64.wrapping_add((v424 as u64))) as *const u8, ix_on(v415, v419), 8);
												v427 = lo::<2, 4>(v423);
												v429 = lo::<2, 4>(shr64(v423, (32u64 as u32) % 64));
												v430 = lo::<2, 4>(v426);
												v432 = lo::<2, 4>(shr64(v426, (32u64 as u32) % 64));
												v433 = and_r(v427, splat(65535u32 as u32));
												v434 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v427.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v136 {
													v437 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v433.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v441 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v437, splat(0u32 as u32)), splat(1))), v320);
													v446 = orr_r(v441, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v437, splat(1u32 as u32)), splat(1))), v321));
													v451 = orr_r(v446, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v437, splat(2u32 as u32)), splat(1))), v322));
													v456 = orr_r(v451, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v437, splat(3u32 as u32)), splat(1))), v323));
													v460 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v456.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v433, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v507 = v460;
													break 'b84;
												} else {
													v462 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v433.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v466 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v462, splat(0u32 as u32)), splat(1))), v320);
													v471 = orr_r(v466, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v462, splat(1u32 as u32)), splat(1))), v321));
													v476 = orr_r(v471, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v462, splat(2u32 as u32)), splat(1))), v322));
													v481 = orr_r(v476, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v462, splat(3u32 as u32)), splat(1))), v323));
													v486 = orr_r(v481, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v462, splat(4u32 as u32)), splat(1))), v324));
													v491 = orr_r(v486, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v462, splat(5u32 as u32)), splat(1))), v325));
													v496 = orr_r(v491, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v462, splat(6u32 as u32)), splat(1))), v326));
													v501 = orr_r(v496, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v462, splat(7u32 as u32)), splat(1))), v327));
													v505 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v501.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v433, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v507 = v505;
													break 'b84;
												}
											}
											'b90: {
												v508 = ceq_r(v434, splat(1u32 as u32));
												v509 = clt_r(v507, v429);
												v510 = and_r(v508, splat(1));
												v512 = and_r(v510, and_r(v509, splat(1)));
												v513 = ceq_r(v434, splat(0u32 as u32));
												v514 = ceq_r(v507, v429);
												v515 = and_r(v513, splat(1));
												v519 = cne_r(orr_r(v512, and_r(v515, and_r(v514, splat(1)))), R([vdupq_n_u32(0); 2]));
												v521 = ceq_r(v434, splat(2u32 as u32));
												v522 = and_r(v415, v521);
												v523 = any(&v522);
												if v523 {
													v528 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v429, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v530 = and_r(v507, splat(0xffff));
													v531 = clt_r(v530, splat(512u32 as u32));
													v532 = v531;
													v533 = and_r(v522, v532);
													v538 = lda_u32(add64(v528, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v530.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v533);
													v544 = bsl_r(v522, and_r(v531, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v538.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v530, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v519);
													v547 = v544;
													break 'b90;
												} else {
													v547 = v519;
													break 'b90;
												}
											}
											v549 = sub_r(R([vdupq_n_u32(0); 2]), and_r(v547, splat(1)));
											v550 = and_r(v549, v430);
											v555 = bsl_r(v415, orr_r(v550, and_r(mvn_r(v549), v432)), v390);
											v556 = bic_r(v415, v130);
											v557 = any(&v556);
											if v557 {
												v559 = v389.wrapping_add(1u32);
												(v388, v389, v390) = (v556, v559, v555);
												continue 'l47;
											} else {
												v393 = v555;
												break 'b61;
											}
										} else {
											v393 = v390;
											break 'b61;
										}
									} else {
										v393 = v390;
										break 'b61;
									}
								}
								'b74: {
									v394 = bic_r(v378, v130);
									v396 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v393.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v397 = and_r(v394, v396);
									v398 = f32::from_bits(2143289344u32 as u32);
									v399 = bsl_r(v397, splat(v398.to_bits()), v372);
									v400 = bsl_r(v397, splat(v398.to_bits()), v373);
									v401 = orr_r(v371, v397);
									v402 = bic_r(v394, v401);
									v403 = bic_r(v402, v130);
									v404 = any(&v403);
									if v404 {
										v564 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v393, splat((1i64 as i32) as u32)));
										v566 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v370.0[r], v403.0[r])));
										v570 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v403, v564), 8);
										v573 = ((lo::<2, 4>(v570)));
										v574 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v566.0[r], v573.0[r], v400.0[r])));
										v575 = bsl_r(v403, v574, v400);
										v579 = ((lo::<2, 4>(shr64(v570, (32u64 as u32) % 64))));
										v580 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v566.0[r], v579.0[r], v399.0[r])));
										v581 = bsl_r(v403, v580, v399);
										(v584, v585) = (v581, v575);
										break 'b74;
									} else {
										(v584, v585) = (v399, v400);
										break 'b74;
									}
								}
								v586 = bic_r(v378, v401);
								v587 = bic_r(v586, v130);
								v588 = any(&v587);
								if v588 {
									v590 = add_r(v370, splat(v72 as u32));
									(v369, v370, v371, v372, v373) = (v587, v590, v401, v584, v585);
									continue 'l33;
								} else {
									(v366, v367) = (v585, v584);
									break 'b34;
								}
							}
						} else {
							(v366, v367) = (v373, v372);
							break 'b34;
						}
					} else {
						(v366, v367) = (v373, v372);
						break 'b34;
					}
				}
			} else {
				(v366, v367) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b34;
			}
		}
		if v132 {
			'b50: {
				v593 = v72.wrapping_shr(1u32 as u32);
				if v132 {
					if ((v593 > 0u32)) {
						(v596, v597, v598) = (v593, v366, v367);
						'l55: loop {
							v600 = (v596.wrapping_mul(v109) as u16);
							v601 = v597;
							v602 = v601;
							v603 = (v600 as u32);
							v604 = { let v = words2(v602); let l = words2(splat(v603 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v606 = v604;
							v607 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v597.0[r], v606.0[r])));
							v608 = v598;
							v610 = { let v = words2(v608); let l = words2(splat(v603 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v612 = v610;
							v613 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v598.0[r], v612.0[r])));
							if v132 {
								v623 = v596.wrapping_shr(1u32 as u32);
								if v132 {
									if ((v623 > 0u32)) {
										(v596, v597, v598) = (v623, v607, v613);
										continue 'l55;
									} else {
										(v615, v616) = (v607, v613);
										break 'b50;
									}
								} else {
									(v615, v616) = (v607, v613);
									break 'b50;
								}
							} else {
								(v615, v616) = (v607, v613);
								break 'b50;
							}
						}
					} else {
						(v615, v616) = (v366, v367);
						break 'b50;
					}
				} else {
					(v615, v616) = (v366, v367);
					break 'b50;
				}
			}
			if v141 {
				v631 = mul_r(splat(2u32 as u32), v135);
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v615, v631, v140); for r in 0..2 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v636 = add_r(v631, splat(1u32 as u32));
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v616, v636, v140); for r in 0..2 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				return;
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

/// `predictForestKernel`'s region 1 (Split(636, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i942f442b0f2eae72(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<2>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v646: R<2>;
	let mut v651: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v660: u32;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v680: R<2>;
	let mut v685: R<2>;
	let mut v665: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v696: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<2>).read_unaligned();
	v66 = (st.add(48) as *const u32).read_unaligned();
	v105 = (st.add(64) as *const u32).read_unaligned();
	v107 = (st.add(80) as *const R<2>).read_unaligned();
	v108 = (st.add(112) as *const R<2>).read_unaligned();
	v116 = (st.add(144) as *const R<2>).read_unaligned();
	v117 = (st.add(176) as *const R<2>).read_unaligned();
	v119 = (st.add(208) as *const R<2>).read_unaligned();
	v120 = (st.add(240) as *const bool).read_unaligned();
	v126 = (st.add(256) as *const R<2>).read_unaligned();
	v127 = (st.add(288) as *const R<2>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v646 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v126, v646, v119); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v651 = add_r(v646, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v127, v651, v119); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v642 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v643 = and_r(v13, v642);
		v644 = any(&v643);
		if v644 {
			'b11: {
				if v644 {
					if ((0u32 < v66)) {
						(v660, v661, v662) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v665 = mul_r(splat(2u32 as u32), add_r(splat(v660.wrapping_mul(v105) as u32), v107));
							v669 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v665.0[r], v643.0[r])));
							v670 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v661.0[r], v669.0[r])));
							v671 = add_r(v665, splat(1u32 as u32));
							v675 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v671.0[r], v643.0[r])));
							v676 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v662.0[r], v675.0[r])));
							if v644 {
								v696 = v660.wrapping_add(1u32);
								if v644 {
									if ((v696 < v66)) {
										(v660, v661, v662) = (v696, v670, v676);
										continue 'l12;
									} else {
										(v678, v679) = (v670, v676);
										break 'b11;
									}
								} else {
									(v678, v679) = (v670, v676);
									break 'b11;
								}
							} else {
								(v678, v679) = (v670, v676);
								break 'b11;
							}
						}
					} else {
						(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v678, v679) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v680 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v678, v680, v643); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v685 = add_r(v680, splat(1u32 as u32));
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v679, v685, v643); for r in 0..2 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9867f9fc2278c134(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v14: R<2>;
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
	let mut v26: u32;
	let mut v32: R<2>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v88: u32;
	let mut v93: u32;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v129: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v167: u64;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v461: R<2>;
	let mut v465: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v481: bool;
	let mut v181: u64;
	let mut v183: u32;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v711: u32;
	let mut v490: R<4>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v195: u64;
	let mut v197: u32;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v498: bool;
	let mut v714: u32;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v513: bool;
	let mut v500: R<2>;
	let mut v718: u16;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: u32;
	let mut v722: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v728: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v754: R<2>;
	let mut v759: R<2>;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: f32;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v746: u32;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v682: R<2>;
	let mut v684: R<2>;
	let mut v688: R<4>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v223: u64;
	let mut v225: u32;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v526: R<2>;
	let mut v528: R<4>;
	let mut v530: R<4>;
	let mut v531: u64;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: bool;
	let mut v544: R<2>;
	let mut v548: R<2>;
	let mut v553: R<2>;
	let mut v558: R<2>;
	let mut v563: R<2>;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v708: R<2>;
	let mut v237: u64;
	let mut v239: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: bool;
	let mut v588: R<2>;
	let mut v592: R<2>;
	let mut v597: R<2>;
	let mut v602: R<2>;
	let mut v607: R<2>;
	let mut v612: R<2>;
	let mut v617: R<2>;
	let mut v622: R<2>;
	let mut v627: R<2>;
	let mut v631: R<2>;
	let mut v636: R<4>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v646: R<4>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v656: R<2>;
	let mut v662: R<2>;
	let mut v665: R<2>;
	let mut v251: u64;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: bool;
	let mut v677: u32;
	let mut v265: u64;
	let mut v267: u32;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v322: u64;
	let mut v324: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v364: u64;
	let mut v366: u32;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v378: u64;
	let mut v380: u32;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v392: u64;
	let mut v394: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v412: R<2>;
	'b5: {
		v14 = k;
		v15 = (*cx.argv.add(0) as u64);
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u32).read_unaligned();
		v32 = R([vdupq_n_u32(0); 2]);
		v57 = (((v15 as u64)) as *const u32).read_unaligned();
		v59 = (((v15.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v15.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v15.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v15.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v15.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v70 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v74 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v70 >= v74)) {
				return;
			} else {
				v79 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v84 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v79 >= v84)) {
					return;
				} else {
					v88 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v93 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v88 >= v93)) {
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
		v98 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v99 = iota(cx.lid0);
		v100 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v101 = and_r(v99, splat(0xffff));
		v104 = ((((v100 as u16)) as u32)).checked_div(v65).unwrap_or(0);
		v105 = v101;
		v106 = bsl_r(v14, { let w0 = words2(v105); let w1 = words2(splat(v104 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v107 = bsl_r(v14, { let w0 = words2(v105); let w1 = words2(splat(v104 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v109 = add_r(splat(v98.wrapping_mul(v104) as u32), v106);
		v110 = (v65 == 1u32);
		if v110 {
			v112 = cge_r(v109, splat(v57 as u32));
			v115 = v112;
			break 'b12;
		} else {
			v115 = splat(if v110 { u32::MAX } else { 0 });
			break 'b12;
		}
	}
	v116 = v115;
	v117 = and_r(v14, v116);
	v118 = bic_r(v14, v117);
	v119 = any(&v118);
	if v119 {
		'b19: {
			v121 = v57.checked_div(v59).unwrap_or(0);
			v122 = bsl_r(v118, { let w0 = words2(v109); let w1 = words2(splat(v121 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v124 = sub_r(v109, mul_r(v122, splat(v121 as u32)));
			v126 = add_r(mul_r(v124, splat(v59 as u32)), v122);
			v127 = clt_r(v109, splat(v57 as u32));
			v128 = (v61 <= 8u32);
			v129 = (v61 <= 16u32);
			if v129 {
				'b22: {
					v134 = and_r(v127, ceq_r(v107, splat(0u32 as u32)));
					v135 = and_r(v118, v134);
					v136 = any(&v135);
					if v136 {
						'b25: {
							if ((0u32 < v61)) {
								v167 = v16.wrapping_add((((0u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v169 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v171 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v167, ((v169 as u16)), v124);
								v172 = v171;
								v175 = v172;
								break 'b25;
							} else {
								v175 = splat(0u32 as u32);
								break 'b25;
							}
						}
						'b38: {
							if ((1u32 < v61)) {
								v181 = v16.wrapping_add((((1u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v183 = (((v17.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v185 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v181, ((v183 as u16)), v124);
								v186 = v185;
								v189 = v186;
								break 'b38;
							} else {
								v189 = splat(0u32 as u32);
								break 'b38;
							}
						}
						'b49: {
							if ((2u32 < v61)) {
								v195 = v16.wrapping_add((((2u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v197 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v199 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v195, ((v197 as u16)), v124);
								v200 = v199;
								v203 = v200;
								break 'b49;
							} else {
								v203 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							if ((3u32 < v61)) {
								v209 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v211 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v213 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v209, ((v211 as u16)), v124);
								v214 = v213;
								v217 = v214;
								break 'b62;
							} else {
								v217 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							if ((4u32 < v61)) {
								v223 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v225 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v227 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v223, ((v225 as u16)), v124);
								v228 = v227;
								v231 = v228;
								break 'b75;
							} else {
								v231 = splat(0u32 as u32);
								break 'b75;
							}
						}
						'b85: {
							if ((5u32 < v61)) {
								v237 = v16.wrapping_add((((5u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v239 = (((v17.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v241 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v237, ((v239 as u16)), v124);
								v242 = v241;
								v245 = v242;
								break 'b85;
							} else {
								v245 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b91: {
							if ((6u32 < v61)) {
								v251 = v16.wrapping_add((((6u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v253 = (((v17.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v255 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v251, ((v253 as u16)), v124);
								v256 = v255;
								v259 = v256;
								break 'b91;
							} else {
								v259 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b96: {
							if ((7u32 < v61)) {
								v265 = v16.wrapping_add((((7u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v267 = (((v17.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v269 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v265, ((v267 as u16)), v124);
								v270 = v269;
								v273 = v270;
								break 'b96;
							} else {
								v273 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v276 = bsl_r(v135, orr_r(v175, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v189.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v279 = bsl_r(v135, orr_r(v203, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v217.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v282 = bsl_r(v135, orr_r(v231, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v245.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v285 = bsl_r(v135, orr_r(v259, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v128)) {
							'b101: {
								if ((8u32 < v61)) {
									v294 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v296 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v298 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v294, ((v296 as u16)), v124);
									v299 = v298;
									v302 = v299;
									break 'b101;
								} else {
									v302 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								if ((9u32 < v61)) {
									v308 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v310 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v312 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v308, ((v310 as u16)), v124);
									v313 = v312;
									v316 = v313;
									break 'b104;
								} else {
									v316 = splat(0u32 as u32);
									break 'b104;
								}
							}
							'b107: {
								if ((10u32 < v61)) {
									v322 = v16.wrapping_add((((10u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v324 = (((v17.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v326 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v322, ((v324 as u16)), v124);
									v327 = v326;
									v330 = v327;
									break 'b107;
								} else {
									v330 = splat(0u32 as u32);
									break 'b107;
								}
							}
							'b110: {
								if ((11u32 < v61)) {
									v336 = v16.wrapping_add((((11u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v338 = (((v17.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v340 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v336, ((v338 as u16)), v124);
									v341 = v340;
									v344 = v341;
									break 'b110;
								} else {
									v344 = splat(0u32 as u32);
									break 'b110;
								}
							}
							'b113: {
								if ((12u32 < v61)) {
									v350 = v16.wrapping_add((((12u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v352 = (((v17.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v354 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v350, ((v352 as u16)), v124);
									v355 = v354;
									v358 = v355;
									break 'b113;
								} else {
									v358 = splat(0u32 as u32);
									break 'b113;
								}
							}
							'b116: {
								if ((13u32 < v61)) {
									v364 = v16.wrapping_add((((13u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v366 = (((v17.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v368 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v364, ((v366 as u16)), v124);
									v369 = v368;
									v372 = v369;
									break 'b116;
								} else {
									v372 = splat(0u32 as u32);
									break 'b116;
								}
							}
							'b119: {
								if ((14u32 < v61)) {
									v378 = v16.wrapping_add((((14u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v380 = (((v17.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v382 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v378, ((v380 as u16)), v124);
									v383 = v382;
									v386 = v383;
									break 'b119;
								} else {
									v386 = splat(0u32 as u32);
									break 'b119;
								}
							}
							'b122: {
								if ((15u32 < v61)) {
									v392 = v16.wrapping_add((((15u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v394 = (((v17.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v396 = i5221f7802a75f439(cx, fp.wrapping_add(27648), v135, v392, ((v394 as u16)), v124);
									v397 = v396;
									v400 = v397;
									break 'b122;
								} else {
									v400 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v403 = bsl_r(v135, orr_r(v302, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v316.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v406 = bsl_r(v135, orr_r(v330, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v344.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v409 = bsl_r(v135, orr_r(v358, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v372.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v412 = bsl_r(v135, orr_r(v386, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v400.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							(v154, v155, v156, v157, v158, v159, v160, v161) = (v276, v279, v282, v285, v403, v406, v409, v412);
							break 'b22;
						} else {
							(v154, v155, v156, v157, v158, v159, v160, v161) = (v276, v279, v282, v285, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b22;
						}
					} else {
						(v154, v155, v156, v157, v158, v159, v160, v161) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b22;
					}
				}
				if ((v65 > 1u32)) {
					v414 = v154;
					v415 = and_r(v106, splat(0xffff));
					v416 = v414;
					v417 = v415;
					v418 = { let v = words2(v416); let l = words2(v417); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v420 = v418;
					v423 = { let v = words2(v155); let l = words2(v417); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v425 = v423;
					v428 = { let v = words2(v156); let l = words2(v417); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v430 = v428;
					v433 = { let v = words2(v157); let l = words2(v417); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v435 = v433;
					if ((!v128)) {
						v441 = { let v = words2(v158); let l = words2(v417); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v443 = v441;
						v446 = { let v = words2(v159); let l = words2(v417); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v448 = v446;
						v451 = { let v = words2(v160); let l = words2(v417); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v453 = v451;
						v456 = { let v = words2(v161); let l = words2(v417); let b = bits(&v118); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v458 = v456;
						(v139, v140, v141, v142, v143, v144, v145, v146) = (v420, v425, v430, v435, v443, v448, v453, v458);
						break 'b19;
					} else {
						(v139, v140, v141, v142, v143, v144, v145, v146) = (v420, v425, v430, v435, v158, v159, v160, v161);
						break 'b19;
					}
				} else {
					(v139, v140, v141, v142, v143, v144, v145, v146) = (v154, v155, v156, v157, v158, v159, v160, v161);
					break 'b19;
				}
			} else {
				(v139, v140, v141, v142, v143, v144, v145, v146) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b29: {
			v147 = v127;
			v148 = and_r(v118, v147);
			v149 = any(&v148);
			if v149 {
				v461 = add_r(v122, splat(1u32 as u32));
				v465 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v461.0[r], v148.0[r])));
				v469 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v122.0[r], v148.0[r])));
				v470 = add_r(v469, v107);
				(v476, v477, v478, v479, v480) = (v148, v470, v32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l28: loop {
					v481 = any(&v476);
					if v481 {
						v484 = clt_r(v477, v465);
						v485 = and_r(v476, v484);
						v486 = any(&v485);
						if v486 {
							v490 = mul64(cat_w(v477, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v492 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v477.0[r], v485.0[r])));
							(v495, v496, v497) = (v485, 0u32, v492);
							'l45: loop {
								'b59: {
									v498 = any(&v495);
									if v498 {
										'b63: {
											v513 = (v496 < v63);
											if v513 {
												v517 = bsl_r(v495, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v497.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v513 { u32::MAX } else { 0 }));
												v520 = v517;
												break 'b63;
											} else {
												v520 = splat(if v513 { u32::MAX } else { 0 });
												break 'b63;
											}
										}
										v521 = v520;
										v522 = and_r(v495, v521);
										v523 = any(&v522);
										if v523 {
											'b82: {
												v526 = mul_r(v497, splat(2u32 as u32));
												v528 = mul64(cat_w(v526, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
												v530 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v522, v526), 8);
												v531 = v18.wrapping_add(8u64);
												v533 = ld_u64((0u64.wrapping_add((v531 as u64))) as *const u8, ix_on(v522, v526), 8);
												v534 = lo::<2, 4>(v530);
												v536 = lo::<2, 4>(shr64(v530, (32u64 as u32) % 64));
												v537 = lo::<2, 4>(v533);
												v539 = lo::<2, 4>(shr64(v533, (32u64 as u32) % 64));
												v540 = and_r(v534, splat(65535u32 as u32));
												v541 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v534.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v128 {
													v544 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v540.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v548 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v544, splat(0u32 as u32)), splat(1))), v139);
													v553 = orr_r(v548, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v544, splat(1u32 as u32)), splat(1))), v140));
													v558 = orr_r(v553, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v544, splat(2u32 as u32)), splat(1))), v141));
													v563 = orr_r(v558, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v544, splat(3u32 as u32)), splat(1))), v142));
													v567 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v563.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v540, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v570 = v567;
													break 'b82;
												} else {
													if v129 {
														v588 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v540.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v592 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(0u32 as u32)), splat(1))), v139);
														v597 = orr_r(v592, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(1u32 as u32)), splat(1))), v140));
														v602 = orr_r(v597, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(2u32 as u32)), splat(1))), v141));
														v607 = orr_r(v602, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(3u32 as u32)), splat(1))), v142));
														v612 = orr_r(v607, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(4u32 as u32)), splat(1))), v143));
														v617 = orr_r(v612, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(5u32 as u32)), splat(1))), v144));
														v622 = orr_r(v617, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(6u32 as u32)), splat(1))), v145));
														v627 = orr_r(v622, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v588, splat(7u32 as u32)), splat(1))), v146));
														v631 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v627.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v540, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v570 = v631;
														break 'b82;
													} else {
														v636 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v540, splat(v67 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v640 = i115a0cd528e92138(cx, fp.wrapping_add(27648), v522, v636, and_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v534.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v124);
														v641 = v640;
														v570 = v641;
														break 'b82;
													}
												}
											}
											'b90: {
												v571 = ceq_r(v541, splat(1u32 as u32));
												v572 = clt_r(v570, v536);
												v573 = and_r(v571, splat(1));
												v575 = and_r(v573, and_r(v572, splat(1)));
												v576 = ceq_r(v541, splat(0u32 as u32));
												v577 = ceq_r(v570, v536);
												v578 = and_r(v576, splat(1));
												v582 = cne_r(orr_r(v575, and_r(v578, and_r(v577, splat(1)))), R([vdupq_n_u32(0); 2]));
												v584 = ceq_r(v541, splat(2u32 as u32));
												v585 = and_r(v522, v584);
												v586 = any(&v585);
												if v586 {
													v646 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v536, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v648 = and_r(v570, splat(0xffff));
													v649 = clt_r(v648, splat(512u32 as u32));
													v650 = v649;
													v651 = and_r(v585, v650);
													v656 = lda_u32(add64(v646, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v648.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v651);
													v662 = bsl_r(v585, and_r(v649, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v656.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v648, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v582);
													v665 = v662;
													break 'b90;
												} else {
													v665 = v582;
													break 'b90;
												}
											}
											v667 = sub_r(R([vdupq_n_u32(0); 2]), and_r(v665, splat(1)));
											v668 = and_r(v667, v537);
											v673 = bsl_r(v522, orr_r(v668, and_r(mvn_r(v667), v539)), v497);
											v674 = bic_r(v522, v117);
											v675 = any(&v674);
											if v675 {
												v677 = v496.wrapping_add(1u32);
												(v495, v496, v497) = (v674, v677, v673);
												continue 'l45;
											} else {
												v500 = v673;
												break 'b59;
											}
										} else {
											v500 = v497;
											break 'b59;
										}
									} else {
										v500 = v497;
										break 'b59;
									}
								}
								'b72: {
									v501 = bic_r(v485, v117);
									v503 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v500.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v504 = and_r(v501, v503);
									v505 = f32::from_bits(2143289344u32 as u32);
									v506 = bsl_r(v504, splat(v505.to_bits()), v479);
									v507 = bsl_r(v504, splat(v505.to_bits()), v480);
									v508 = orr_r(v478, v504);
									v509 = bic_r(v501, v508);
									v510 = bic_r(v509, v117);
									v511 = any(&v510);
									if v511 {
										v682 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v500, splat((1i64 as i32) as u32)));
										v684 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v477.0[r], v510.0[r])));
										v688 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v510, v682), 8);
										v691 = ((lo::<2, 4>(v688)));
										v692 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v684.0[r], v691.0[r], v507.0[r])));
										v693 = bsl_r(v510, v692, v507);
										v697 = ((lo::<2, 4>(shr64(v688, (32u64 as u32) % 64))));
										v698 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v684.0[r], v697.0[r], v506.0[r])));
										v699 = bsl_r(v510, v698, v506);
										(v702, v703) = (v699, v693);
										break 'b72;
									} else {
										(v702, v703) = (v506, v507);
										break 'b72;
									}
								}
								v704 = bic_r(v485, v508);
								v705 = bic_r(v704, v117);
								v706 = any(&v705);
								if v706 {
									v708 = add_r(v477, splat(v65 as u32));
									(v476, v477, v478, v479, v480) = (v705, v708, v508, v702, v703);
									continue 'l28;
								} else {
									(v473, v474) = (v703, v702);
									break 'b29;
								}
							}
						} else {
							(v473, v474) = (v480, v479);
							break 'b29;
						}
					} else {
						(v473, v474) = (v480, v479);
						break 'b29;
					}
				}
			} else {
				(v473, v474) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b29;
			}
		}
		if v119 {
			'b48: {
				v711 = v65.wrapping_shr(1u32 as u32);
				if v119 {
					if ((v711 > 0u32)) {
						(v714, v715, v716) = (v711, v473, v474);
						'l52: loop {
							v718 = (v714.wrapping_mul(v104) as u16);
							v719 = v715;
							v720 = v719;
							v721 = (v718 as u32);
							v722 = { let v = words2(v720); let l = words2(splat(v721 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v724 = v722;
							v725 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v715.0[r], v724.0[r])));
							v726 = v716;
							v728 = { let v = words2(v726); let l = words2(splat(v721 as u32)); let b = bits(&v118); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v730 = v728;
							v731 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v716.0[r], v730.0[r])));
							if v119 {
								v746 = v714.wrapping_shr(1u32 as u32);
								if v119 {
									if ((v746 > 0u32)) {
										(v714, v715, v716) = (v746, v725, v731);
										continue 'l52;
									} else {
										(v733, v734) = (v725, v731);
										break 'b48;
									}
								} else {
									(v733, v734) = (v725, v731);
									break 'b48;
								}
							} else {
								(v733, v734) = (v725, v731);
								break 'b48;
							}
						}
					} else {
						(v733, v734) = (v473, v474);
						break 'b48;
					}
				} else {
					(v733, v734) = (v473, v474);
					break 'b48;
				}
			}
			v737 = and_r(v127, ceq_r(v107, splat(0u32 as u32)));
			v738 = and_r(v118, v737);
			v739 = any(&v738);
			if v739 {
				v754 = mul_r(splat(2u32 as u32), v126);
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v733, v754, v738); for r in 0..2 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v759 = add_r(v754, splat(1u32 as u32));
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v734, v759, v738); for r in 0..2 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				return;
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

/// `scanFlatTreesKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ia77949cfbf3b8bf4(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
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
		v0 = R([vdupq_n_u32(u32::MAX); 2]);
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

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iad0686253e29ec50(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v53 = R(core::array::from_fn::<_, 2, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(4 * r), v47.0[r])));
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v58.0[r], v47.0[r])));
		{ let v: R<2> = v62; for r in 0..2 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(4 * r), v.0[r], v47.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `markCodesKernel`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iaf21112e6675aea6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	v46 = bic_r(v1, v45);
	v47 = any(&v46);
	if v47 {
		v52 = R(core::array::from_fn::<_, 2, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(4 * r), v46.0[r])));
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(1u32 as u32), v56, v46); for r in 0..2 { scatter_u32((0u64.wrapping_add((v4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib69f0504bd17cbd8(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v27: f32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v34: u32;
	let mut v36: u16;
	let mut v38: u16;
	let mut v40: u32;
	let mut v42: i32;
	let mut v44: f32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v77: R<2>;
	let mut v67: u32;
	let mut v72: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v86: u32;
	let mut v89: i32;
	let mut v91: i32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v102: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v106: u32;
	let mut v111: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v115: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v122: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v178: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v189: R<4>;
	let mut v187: R<4>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v216: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v244: R<2>;
	let mut v250: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v237: R<2>;
	let mut v239: f32;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v261: R<4>;
	let mut v265: R<2>;
	'b5: {
		v7 = k;
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v27 = 0.0f32;
		v32 = 0u32;
		v33 = false;
		v34 = (((v8 as u64)) as *const u32).read_unaligned();
		v36 = (((v8.wrapping_add(4u64) as u64)) as *const u16).read_unaligned();
		v38 = (((v8.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
		v40 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v8.wrapping_add(12u64) as u64)) as *const i32).read_unaligned();
		v44 = (((v8.wrapping_add(16u64) as u64)) as *const f32).read_unaligned();
		v46 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v47 = (v13 != 0);
		if v47 {
			v49 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v53 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v49 >= v53)) {
				return;
			} else {
				v58 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v63 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v58 >= v63)) {
					return;
				} else {
					v67 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v72 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v67 >= v72)) {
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
		v77 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v47 {
			v82 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v84 = v82.wrapping_mul(v83);
			v88 = v84;
			break 'b12;
		} else {
			v86 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v88 = v86;
			break 'b12;
		}
	}
	'b15: {
		v89 = (v36 as i32);
		v91 = v89.wrapping_add(((v38 as i32)));
		v93 = (v91.wrapping_add((1i64 as i32)) as u32);
		if ((v93 >= 64u32)) {
			v96 = ((-1i64 as i32) as u64);
			v102 = v96;
			break 'b15;
		} else {
			v100 = 1u64.wrapping_shl(((v93 as u64)) as u32).wrapping_sub(1u64);
			v102 = v100;
			break 'b15;
		}
	}
	'b18: {
		v103 = (v38 as u32);
		if ((v103 >= 32u32)) {
			v106 = ((-1i64 as i32) as u32);
			v111 = v106;
			break 'b18;
		} else {
			v109 = 1u32.wrapping_shl(v103 as u32).wrapping_sub(1u32);
			v111 = v109;
			break 'b18;
		}
	}
	'b21: {
		v112 = (v36 as u32);
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v120 = v115;
			break 'b21;
		} else {
			v118 = 1u32.wrapping_shl(v112 as u32).wrapping_sub(1u32);
			v120 = v118;
			break 'b21;
		}
	}
	v122 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v124, v125, v126, v127, v128, v129, v130, v131) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v132 = any(&v124);
		if v132 {
			v135 = clt_r(v125, splat(v40 as u32));
			v136 = and_r(v124, v135);
			v137 = any(&v136);
			if v137 {
				'b29: {
					v140 = (v93 as i64);
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 2])));
					v144 = lo::<2, 4>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<2, 4>(sub64(v142, cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
						v158 = sub_r(splat(v93 as u32), v157);
						v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
						v164 = shrv64(v162, and_r(lo::<2, 4>(cat_w(v148, R([vdupq_n_u32(0); 2]))), splat(63)));
						v166 = cgt_r(v158, splat(0u32 as u32));
						v167 = and_r(v152, v166);
						v168 = add_r(v144, splat(1u32 as u32));
						v172 = ld_u64(base_on(&v167, 0u64.wrapping_add((v9 as u64))), ix_on(v167, v168), 8);
						v178 = bsl_w(v152, and_r(bsl_w(v167, orr_r(v164, shlv64(v172, and_r(lo::<2, 4>(cat_w(v157, R([vdupq_n_u32(0); 2]))), splat(63)))), v164), splat64(v102 as u64)), splat64(0u64 as u64));
						v181 = v178;
						break 'b29;
					} else {
						v181 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v103 == 0u32)) {
						v184 = cat_w(v125, R([vdupq_n_u32(0); 2]));
						v189 = v184;
						break 'b32;
					} else {
						v187 = and_r(v181, splat64(((v111 as u64)) as u64));
						v189 = v187;
						break 'b32;
					}
				}
				'b35: {
					v191 = bsl_r(v136, (lo::<2, 4>(v189)), v126);
					v192 = (v38 as u64);
					v193 = shr64(v181, (v192 as u32) % 64);
					v196 = lo::<2, 4>(and_r(v193, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v200 = R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(({ let w0 = words2(v196); regs2(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) }).0[r], splat(v44.to_bits()).0[r])));
						v204 = v200;
						break 'b35;
					} else {
						if ((v42 == (2i64 as i32))) {
							v230 = v196;
							v204 = v230;
							break 'b35;
						} else {
							if ((v42 == (1i64 as i32))) {
								v237 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v10 as u64))) as *const u32, v196.0[r], v136.0[r])));
								v204 = v237;
								break 'b35;
							} else {
								v239 = f32::from_bits(2139095040u32 as u32);
								v204 = splat(v239.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v205 = bsl_r(v136, v204, v127);
					v208 = bsl_r(v136, ne64(and_r(v181, splat64(v122 as u64)), splat64(0u64 as u64)), v128);
					v209 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v191; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = v205; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					{ let v = and_r(v208, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v216 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v219 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v221 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r))));
					v223 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v224 = bsl_r(v136, v219, v129);
					v225 = bsl_r(v136, v221, v130);
					v226 = bsl_r(v136, v223, v131);
					if ((v46 != 0u32)) {
						v244 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v224.0[r], v136.0[r])));
						v250 = v244;
						break 'b42;
					} else {
						v246 = v226;
						v247 = bic_r(v136, v246);
						v248 = bsl_r(v247, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v250 = v248;
						break 'b42;
					}
				}
				v251 = mul_r(splat(2u32 as u32), v125);
				v254 = add64(splat64(v12 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v256 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(({ let w0 = words2(v225); regs2(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }).0[r], v250.0[r], v225.0[r])));
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (v256, v251, v136); for r in 0..2 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let (v, ix, km): (R<2>, R<2>, R<2>) = (R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(v225.0[r], v250.0[r]))), v258, v136); for r in 0..2 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				if v137 {
					v265 = add_r(v125, splat(v88 as u32));
					(v124, v125, v126, v127, v128, v129, v130, v131) = (v136, v265, v191, v205, v208, v224, v225, v226);
					continue 'l22;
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
}

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ibb7720acd7441292(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v71: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v75: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: bool;
	let mut v125: bool;
	let mut v458: u64;
	let mut v136: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: bool;
	let mut v151: u64;
	let mut v152: i16;
	let mut v157: u64;
	let mut v158: i16;
	let mut v191: u64;
	let mut v193: u32;
	let mut v200: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v163: u64;
	let mut v164: i32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v211: u8;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u8;
	let mut v215: u32;
	let mut v171: u64;
	let mut v172: i32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v225: u64;
	let mut v229: i16;
	let mut v233: u32;
	let mut v179: u64;
	let mut v180: i32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v218: bool;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v247: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v223: bool;
	let mut v252: u32;
	let mut v255: u32;
	let mut v356: u64;
	let mut v357: i16;
	let mut v372: bool;
	let mut v373: u32;
	let mut v244: bool;
	let mut v258: u64;
	let mut v259: u32;
	let mut v364: u64;
	let mut v365: i16;
	let mut v366: u32;
	let mut v368: u32;
	let mut v262: i16;
	let mut v277: bool;
	let mut v278: u32;
	let mut v375: u32;
	let mut v376: i16;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v385: u32;
	let mut v427: u64;
	let mut v431: u64;
	let mut v436: u32;
	let mut v438: u32;
	let mut v269: u64;
	let mut v270: i16;
	let mut v271: u32;
	let mut v273: u32;
	let mut v390: u64;
	let mut v391: i16;
	let mut v280: u32;
	let mut v281: i16;
	let mut v283: u32;
	let mut v286: u64;
	let mut v287: u64;
	let mut v289: u64;
	let mut v290: u32;
	let mut v332: u64;
	let mut v336: u64;
	let mut v341: u32;
	let mut v343: u32;
	let mut v396: u64;
	let mut v397: i16;
	let mut v295: u64;
	let mut v296: i16;
	let mut v402: u64;
	let mut v403: i32;
	let mut v404: u64;
	let mut v405: i32;
	let mut v301: u64;
	let mut v302: i16;
	let mut v410: u64;
	let mut v411: i32;
	let mut v412: u64;
	let mut v413: i32;
	let mut v307: u64;
	let mut v308: i32;
	let mut v309: u64;
	let mut v310: i32;
	let mut v418: u64;
	let mut v419: i32;
	let mut v420: u64;
	let mut v421: i32;
	let mut v315: u64;
	let mut v316: i32;
	let mut v317: u64;
	let mut v318: i32;
	let mut v323: u64;
	let mut v324: i32;
	let mut v325: u64;
	let mut v326: i32;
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
		v15 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v20 = (cx.tg as u64).wrapping_add(0);
		v21 = (cx.tg as u64).wrapping_add(128);
		v22 = (cx.tg as u64).wrapping_add(160);
		v36 = (((v7 as u64)) as *const u32).read_unaligned();
		v38 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v14 != 0)) {
			v43 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v47 = (((v14.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v43 >= v47)) {
				return;
			} else {
				v52 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v57 = (((v14.wrapping_add((((v15.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v52 >= v57)) {
					return;
				} else {
					v61 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v66 = (((v14.wrapping_add((((v15.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v61 >= v66)) {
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
	v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v71 >= v36)) {
		return;
	} else {
		'b14: {
			v75 = (v71 as u64);
			v77 = v9.wrapping_add(v75.wrapping_mul(28u64));
			v78 = (fp as u64).wrapping_add(10496);
			core::ptr::write_bytes((v78 as u64) as *mut u8, 0, 32);
			(((v78 as u64)) as *mut u32).write_unaligned(0u32);
			v81 = (fp as u64).wrapping_add(10500);
			(((v81 as u64)) as *mut u32).write_unaligned(0u32);
			v83 = (fp as u64).wrapping_add(10504);
			(((v83 as u64)) as *mut u32).write_unaligned(0u32);
			v85 = (fp as u64).wrapping_add(10508);
			(((v85 as u64)) as *mut u32).write_unaligned(0u32);
			v87 = (fp as u64).wrapping_add(10512);
			(((v87 as u64)) as *mut u32).write_unaligned(0u32);
			v89 = (fp as u64).wrapping_add(10516);
			(((v89 as u64)) as *mut u32).write_unaligned(0u32);
			v91 = (fp as u64).wrapping_add(10520);
			(((v91 as u64)) as *mut i32).write_unaligned((0i64 as i32));
			v93 = (fp as u64).wrapping_add(10524);
			(((v93 as u64)) as *mut u32).write_unaligned(0u32);
			v96 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v103 = v97;
				break 'b14;
			} else {
				v100 = (((v77 as u64)) as *const u32).read_unaligned();
				v101 = (v100 < v40);
				if v101 {
					v106 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 > 0u32);
					v103 = v107;
					break 'b14;
				} else {
					v103 = v101;
					break 'b14;
				}
			}
		}
		'b19: {
			if v103 {
				v114 = v103;
				break 'b19;
			} else {
				v111 = (((v77 as u64)) as *const u32).read_unaligned();
				v112 = (v111 > 31u32);
				v114 = v112;
				break 'b19;
			}
		}
		'b24: {
			if ((!v114)) {
				'b25: {
					v120 = v10.wrapping_add((((v71.wrapping_mul(v38) as u64)).wrapping_mul(8u64)));
					v121 = (((v77 as u64)) as *const u32).read_unaligned();
					v122 = (v121 > 0u32);
					if v122 {
						v129 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v130 = (v129 > 0u32);
						v133 = v130;
						break 'b25;
					} else {
						v133 = v122;
						break 'b25;
					}
				}
				'b32: {
					if v133 {
						v136 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v139 = v11.wrapping_add((((v136 as u64)).wrapping_mul(40u64)));
						v140 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v139 as u64) as *const u8, (v140 as u64) as *mut u8, 40);
						v142 = (fp as u64).wrapping_add(18464);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						if ((v143 == 0u32)) {
							v147 = false;
							break 'b32;
						} else {
							v151 = (fp as u64).wrapping_add(18436);
							v152 = (((v151 as u64)) as *const i16).read_unaligned();
							if ((((v152 as i32)) < (0i64 as i32))) {
								v147 = false;
								break 'b32;
							} else {
								v157 = (fp as u64).wrapping_add(18438);
								v158 = (((v157 as u64)) as *const i16).read_unaligned();
								if ((((v158 as i32)) < (0i64 as i32))) {
									v147 = false;
									break 'b32;
								} else {
									v163 = (fp as u64).wrapping_add(18448);
									v164 = (((v163 as u64)) as *const i32).read_unaligned();
									v165 = (fp as u64).wrapping_add(18460);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									if ((v164.wrapping_add(v166) == (0i64 as i32))) {
										v147 = false;
										break 'b32;
									} else {
										v171 = (fp as u64).wrapping_add(18440);
										v172 = (((v171 as u64)) as *const i32).read_unaligned();
										v173 = (fp as u64).wrapping_add(18452);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										if ((v172.wrapping_add(v174) == (0i64 as i32))) {
											v147 = false;
											break 'b32;
										} else {
											v179 = (fp as u64).wrapping_add(18444);
											v180 = (((v179 as u64)) as *const i32).read_unaligned();
											v181 = (fp as u64).wrapping_add(18456);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											if ((v180.wrapping_add(v182) == (0i64 as i32))) {
												v147 = false;
												break 'b32;
											} else {
												v147 = true;
												break 'b32;
											}
										}
									}
								}
							}
						}
					} else {
						v147 = v133;
						break 'b32;
					}
				}
				if ((!v147)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v191 = v20.wrapping_add(0u64);
					v193 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v191 as u64)) as *mut u32).write_unaligned(v193);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v200, v201, v202, v203, v204) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l39: loop {
						'b52: {
							'b57: {
								v205 = v200.wrapping_sub(1u32);
								v206 = (v205 as u64);
								v209 = (((v20.wrapping_add(v206.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v211 = (((v21.wrapping_add(v206) as u64)) as *const u8).read_unaligned();
								v212 = (v211 as u32);
								v213 = v22.wrapping_add(v206);
								v214 = (((v213 as u64)) as *const u8).read_unaligned();
								v215 = (v214 as u32);
								if ((v215 == 0u32)) {
									v225 = (v209 as u64);
									v229 = (((v11.wrapping_add(v225.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v233 = (((v8.wrapping_add((((v229 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v233 & 65535u32)) == 65535u32)) {
										(v218, v219, v220, v221, v222) = (false, v201, v203, v202, v204);
										break 'b52;
									} else {
										'b60: {
											v247 = v201.wrapping_add(1u32);
											if ((((v233.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v252 = v202.wrapping_add(1u32);
												v255 = v252;
												break 'b60;
											} else {
												v255 = v202;
												break 'b60;
											}
										}
										'b78: {
											(((v213 as u64)) as *mut u8).write_unaligned(1u8);
											v258 = v12.wrapping_add(v225.wrapping_mul(4u64));
											v259 = v212.wrapping_add(1u32);
											if ((v259 < v121)) {
												v262 = (((v258 as u64)) as *const i16).read_unaligned();
												if ((((v262 as i32)) >= (0i64 as i32))) {
													v269 = v120.wrapping_add((((v259 as u64)).wrapping_mul(8u64)));
													v270 = (((v258 as u64)) as *const i16).read_unaligned();
													v271 = (v270 as u32);
													v273 = (((v269.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v271 < v273)) {
														v280 = (((v269 as u64)) as *const u32).read_unaligned();
														v281 = (((v258 as u64)) as *const i16).read_unaligned();
														v283 = v280.wrapping_add(((v281 as u32)));
														v286 = v11.wrapping_add((((v283 as u64)).wrapping_mul(40u64)));
														v287 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v286 as u64) as *const u8, (v287 as u64) as *mut u8, 40);
														v289 = (fp as u64).wrapping_add(18464);
														v290 = (((v289 as u64)) as *const u32).read_unaligned();
														if ((v290 == 0u32)) {
															(v277, v278) = (false, v283);
															break 'b78;
														} else {
															v295 = (fp as u64).wrapping_add(18436);
															v296 = (((v295 as u64)) as *const i16).read_unaligned();
															if ((((v296 as i32)) < (0i64 as i32))) {
																(v277, v278) = (false, v283);
																break 'b78;
															} else {
																v301 = (fp as u64).wrapping_add(18438);
																v302 = (((v301 as u64)) as *const i16).read_unaligned();
																if ((((v302 as i32)) < (0i64 as i32))) {
																	(v277, v278) = (false, v283);
																	break 'b78;
																} else {
																	v307 = (fp as u64).wrapping_add(18448);
																	v308 = (((v307 as u64)) as *const i32).read_unaligned();
																	v309 = (fp as u64).wrapping_add(18460);
																	v310 = (((v309 as u64)) as *const i32).read_unaligned();
																	if ((v308.wrapping_add(v310) == (0i64 as i32))) {
																		(v277, v278) = (false, v283);
																		break 'b78;
																	} else {
																		v315 = (fp as u64).wrapping_add(18440);
																		v316 = (((v315 as u64)) as *const i32).read_unaligned();
																		v317 = (fp as u64).wrapping_add(18452);
																		v318 = (((v317 as u64)) as *const i32).read_unaligned();
																		if ((v316.wrapping_add(v318) == (0i64 as i32))) {
																			(v277, v278) = (false, v283);
																			break 'b78;
																		} else {
																			v323 = (fp as u64).wrapping_add(18444);
																			v324 = (((v323 as u64)) as *const i32).read_unaligned();
																			v325 = (fp as u64).wrapping_add(18456);
																			v326 = (((v325 as u64)) as *const i32).read_unaligned();
																			if ((v324.wrapping_add(v326) == (0i64 as i32))) {
																				(v277, v278) = (false, v283);
																				break 'b78;
																			} else {
																				(v277, v278) = (true, v283);
																				break 'b78;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v277, v278) = (false, 0u32);
														break 'b78;
													}
												} else {
													(v277, v278) = (false, 0u32);
													break 'b78;
												}
											} else {
												(v277, v278) = (false, 0u32);
												break 'b78;
											}
										}
										if v277 {
											v332 = (v200 as u64);
											(((v20.wrapping_add(v332.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v278);
											v336 = v21.wrapping_add(v332);
											(((v336 as u64)) as *mut u8).write_unaligned(((v259 as u8)));
											(((v22.wrapping_add(v332) as u64)) as *mut u8).write_unaligned(0u8);
											v341 = v200.wrapping_add(1u32);
											(v239, v240, v241, v242, v243) = (v341, v247, v255, v203, v204);
											break 'b57;
										} else {
											v343 = v203.wrapping_add(1u32);
											if ((v259 > v204)) {
												(v239, v240, v241, v242, v243) = (v200, v247, v255, v343, v259);
												break 'b57;
											} else {
												(v239, v240, v241, v242, v243) = (v200, v247, v255, v343, v204);
												break 'b57;
											}
										}
									}
								} else {
									if ((v215 == 1u32)) {
										'b63: {
											(((v213 as u64)) as *mut u8).write_unaligned(2u8);
											v351 = v12.wrapping_add((((v209 as u64)).wrapping_mul(4u64)));
											v352 = v212.wrapping_add(1u32);
											if ((v352 < v121)) {
												v356 = v351.wrapping_add(2u64);
												v357 = (((v356 as u64)) as *const i16).read_unaligned();
												if ((((v357 as i32)) >= (0i64 as i32))) {
													v364 = v120.wrapping_add((((v352 as u64)).wrapping_mul(8u64)));
													v365 = (((v356 as u64)) as *const i16).read_unaligned();
													v366 = (v365 as u32);
													v368 = (((v364.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v366 < v368)) {
														v375 = (((v364 as u64)) as *const u32).read_unaligned();
														v376 = (((v356 as u64)) as *const i16).read_unaligned();
														v378 = v375.wrapping_add(((v376 as u32)));
														v381 = v11.wrapping_add((((v378 as u64)).wrapping_mul(40u64)));
														v382 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v381 as u64) as *const u8, (v382 as u64) as *mut u8, 40);
														v384 = (fp as u64).wrapping_add(18464);
														v385 = (((v384 as u64)) as *const u32).read_unaligned();
														if ((v385 == 0u32)) {
															(v372, v373) = (false, v378);
															break 'b63;
														} else {
															v390 = (fp as u64).wrapping_add(18436);
															v391 = (((v390 as u64)) as *const i16).read_unaligned();
															if ((((v391 as i32)) < (0i64 as i32))) {
																(v372, v373) = (false, v378);
																break 'b63;
															} else {
																v396 = (fp as u64).wrapping_add(18438);
																v397 = (((v396 as u64)) as *const i16).read_unaligned();
																if ((((v397 as i32)) < (0i64 as i32))) {
																	(v372, v373) = (false, v378);
																	break 'b63;
																} else {
																	v402 = (fp as u64).wrapping_add(18448);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (fp as u64).wrapping_add(18460);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v372, v373) = (false, v378);
																		break 'b63;
																	} else {
																		v410 = (fp as u64).wrapping_add(18440);
																		v411 = (((v410 as u64)) as *const i32).read_unaligned();
																		v412 = (fp as u64).wrapping_add(18452);
																		v413 = (((v412 as u64)) as *const i32).read_unaligned();
																		if ((v411.wrapping_add(v413) == (0i64 as i32))) {
																			(v372, v373) = (false, v378);
																			break 'b63;
																		} else {
																			v418 = (fp as u64).wrapping_add(18444);
																			v419 = (((v418 as u64)) as *const i32).read_unaligned();
																			v420 = (fp as u64).wrapping_add(18456);
																			v421 = (((v420 as u64)) as *const i32).read_unaligned();
																			if ((v419.wrapping_add(v421) == (0i64 as i32))) {
																				(v372, v373) = (false, v378);
																				break 'b63;
																			} else {
																				(v372, v373) = (true, v378);
																				break 'b63;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v372, v373) = (false, 0u32);
														break 'b63;
													}
												} else {
													(v372, v373) = (false, 0u32);
													break 'b63;
												}
											} else {
												(v372, v373) = (false, 0u32);
												break 'b63;
											}
										}
										if v372 {
											v427 = (v200 as u64);
											(((v20.wrapping_add(v427.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v373);
											v431 = v21.wrapping_add(v427);
											(((v431 as u64)) as *mut u8).write_unaligned(((v352 as u8)));
											(((v22.wrapping_add(v427) as u64)) as *mut u8).write_unaligned(0u8);
											v436 = v200.wrapping_add(1u32);
											(v239, v240, v241, v242, v243) = (v436, v201, v202, v203, v204);
											break 'b57;
										} else {
											v438 = v203.wrapping_add(1u32);
											if ((v352 > v204)) {
												(v239, v240, v241, v242, v243) = (v200, v201, v202, v438, v352);
												break 'b57;
											} else {
												(v239, v240, v241, v242, v243) = (v200, v201, v202, v438, v204);
												break 'b57;
											}
										}
									} else {
										(v239, v240, v241, v242, v243) = (v205, v201, v202, v203, v204);
										break 'b57;
									}
								}
							}
							v244 = any(&v6);
							if v244 {
								if ((v239 > 0u32)) {
									(v200, v201, v202, v203, v204) = (v239, v240, v241, v242, v243);
									continue 'l39;
								} else {
									(v218, v219, v220, v221, v222) = (true, v240, v242, v241, v243);
									break 'b52;
								}
							} else {
								(v218, v219, v220, v221, v222) = (true, v240, v242, v241, v243);
								break 'b52;
							}
						}
						v223 = any(&v6);
						if v223 {
							if v218 {
								(((v81 as u64)) as *mut u32).write_unaligned(v219);
								(((v85 as u64)) as *mut u32).write_unaligned(v220);
								(((v89 as u64)) as *mut u32).write_unaligned(v221);
								(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v222)));
								break 'b24;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v125 = any(&v6);
		if v125 {
			v458 = v13.wrapping_add(v75.wrapping_mul(32u64));
			core::ptr::copy((v78 as u64) as *const u8, (v458 as u64) as *mut u8, 32);
			return;
		} else {
			return;
		}
	}
}

