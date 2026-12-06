//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8c1eb91bd6ff3f2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v20: R<1>;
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
	let mut v41: R<1>;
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
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v93: u32;
	let mut v98: u32;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v354: R<1>;
	let mut v358: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v374: bool;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v593: u32;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v383: R<2>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v391: bool;
	let mut v596: u32;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v406: bool;
	let mut v393: R<1>;
	let mut v600: u16;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: u32;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v631: R<1>;
	let mut v636: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: f32;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v623: u32;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v564: R<1>;
	let mut v566: R<1>;
	let mut v570: R<2>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v419: R<1>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: u64;
	let mut v426: R<2>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v437: R<1>;
	let mut v441: R<1>;
	let mut v446: R<1>;
	let mut v451: R<1>;
	let mut v456: R<1>;
	let mut v460: R<1>;
	let mut v507: R<1>;
	let mut v462: R<1>;
	let mut v466: R<1>;
	let mut v471: R<1>;
	let mut v476: R<1>;
	let mut v481: R<1>;
	let mut v486: R<1>;
	let mut v491: R<1>;
	let mut v496: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v590: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v528: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v538: R<1>;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v559: u32;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	'b5: {
		v20 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v41 = R([vdupq_n_u32(0); 1]);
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
		v111 = { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v112 = { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = { let w0 = words1(v114); let w1 = words1(splat(v117 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v120 = sub_r(v114, mul_r(v118, splat(v117 as u32)));
		v121 = clt_r(v114, splat(v64 as u32));
		v123 = and_r(v121, clt_r(v120, splat(v116 as u32)));
		v124 = (v72 == 1u32);
		if v124 {
			v126 = ceq_r(v123, R([vdupq_n_u32(0); 1]));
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
						v158 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(0u64), v120);
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v165 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(32u64), v120);
						v168 = v165;
						break 'b28;
					} else {
						v168 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					if ((2u32 < v68)) {
						v172 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(64u64), v120);
						v175 = v172;
						break 'b35;
					} else {
						v175 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					if ((3u32 < v68)) {
						v179 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(96u64), v120);
						v182 = v179;
						break 'b46;
					} else {
						v182 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					if ((4u32 < v68)) {
						v186 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(128u64), v120);
						v189 = v186;
						break 'b58;
					} else {
						v189 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v193 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(160u64), v120);
						v196 = v193;
						break 'b71;
					} else {
						v196 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v200 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(192u64), v120);
						v203 = v200;
						break 'b83;
					} else {
						v203 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v207 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(224u64), v120);
						v210 = v207;
						break 'b89;
					} else {
						v210 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v213 = bsl_r(v140, orr_r(v161, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v168.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v216 = bsl_r(v140, orr_r(v175, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v182.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v219 = bsl_r(v140, orr_r(v189, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v196.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v222 = bsl_r(v140, orr_r(v203, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v210.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v136)) {
					'b97: {
						if ((8u32 < v68)) {
							v229 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(256u64), v120);
							v232 = v229;
							break 'b97;
						} else {
							v232 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						if ((9u32 < v68)) {
							v236 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(288u64), v120);
							v239 = v236;
							break 'b100;
						} else {
							v239 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v243 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(320u64), v120);
							v246 = v243;
							break 'b103;
						} else {
							v246 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v250 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(352u64), v120);
							v253 = v250;
							break 'b106;
						} else {
							v253 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v257 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(384u64), v120);
							v260 = v257;
							break 'b109;
						} else {
							v260 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v264 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(416u64), v120);
							v267 = v264;
							break 'b112;
						} else {
							v267 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v271 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(448u64), v120);
							v274 = v271;
							break 'b115;
						} else {
							v274 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v278 = ia03832f3f6a021f3(cx, fp.wrapping_add(29696), v140, v22.wrapping_add(480u64), v120);
							v281 = v278;
							break 'b118;
						} else {
							v281 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v284 = bsl_r(v140, orr_r(v232, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v239.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v287 = bsl_r(v140, orr_r(v246, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v253.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v290 = bsl_r(v140, orr_r(v260, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v267.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v293 = bsl_r(v140, orr_r(v274, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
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
				v299 = { let v = words1(v297); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v301 = v299;
				v304 = { let v = words1(v148); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v306 = v304;
				v309 = { let v = words1(v149); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v311 = v309;
				v314 = { let v = words1(v150); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v316 = v314;
				if ((!v136)) {
					v334 = { let v = words1(v151); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v336 = v334;
					v339 = { let v = words1(v152); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v341 = v339;
					v344 = { let v = words1(v153); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v346 = v344;
					v349 = { let v = words1(v154); let l = words1(v298); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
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
				v358 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v354.0[r], v329.0[r])));
				v362 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v329.0[r])));
				v363 = add_r(v362, v112);
				(v369, v370, v371, v372, v373) = (v329, v363, v41, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l33: loop {
					v374 = any(&v369);
					if v374 {
						v377 = clt_r(v370, v358);
						v378 = and_r(v369, v377);
						v379 = any(&v378);
						if v379 {
							v383 = mul64(cat_w(v370, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v385 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v370.0[r], v378.0[r])));
							(v388, v389, v390) = (v378, 0u32, v385);
							'l47: loop {
								'b61: {
									v391 = any(&v388);
									if v391 {
										'b66: {
											v406 = (v389 < v70);
											if v406 {
												v410 = bsl_r(v388, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v390.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v406 { u32::MAX } else { 0 }));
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
												v421 = mul64(cat_w(v419, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
												v423 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v415, v419), 8);
												v424 = v27.wrapping_add(8u64);
												v426 = ld_u64((0u64.wrapping_add((v424 as u64))) as *const u8, ix_on(v415, v419), 8);
												v427 = lo::<1, 2>(v423);
												v429 = lo::<1, 2>(shr64(v423, (32u64 as u32) % 64));
												v430 = lo::<1, 2>(v426);
												v432 = lo::<1, 2>(shr64(v426, (32u64 as u32) % 64));
												v433 = and_r(v427, splat(65535u32 as u32));
												v434 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v427.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v136 {
													v437 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v433.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v441 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v437, splat(0u32 as u32)), splat(1))), v320);
													v446 = orr_r(v441, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v437, splat(1u32 as u32)), splat(1))), v321));
													v451 = orr_r(v446, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v437, splat(2u32 as u32)), splat(1))), v322));
													v456 = orr_r(v451, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v437, splat(3u32 as u32)), splat(1))), v323));
													v460 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v433, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v507 = v460;
													break 'b84;
												} else {
													v462 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v433.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v466 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(0u32 as u32)), splat(1))), v320);
													v471 = orr_r(v466, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(1u32 as u32)), splat(1))), v321));
													v476 = orr_r(v471, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(2u32 as u32)), splat(1))), v322));
													v481 = orr_r(v476, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(3u32 as u32)), splat(1))), v323));
													v486 = orr_r(v481, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(4u32 as u32)), splat(1))), v324));
													v491 = orr_r(v486, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(5u32 as u32)), splat(1))), v325));
													v496 = orr_r(v491, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(6u32 as u32)), splat(1))), v326));
													v501 = orr_r(v496, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v462, splat(7u32 as u32)), splat(1))), v327));
													v505 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v501.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v433, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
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
												v519 = cne_r(orr_r(v512, and_r(v515, and_r(v514, splat(1)))), R([vdupq_n_u32(0); 1]));
												v521 = ceq_r(v434, splat(2u32 as u32));
												v522 = and_r(v415, v521);
												v523 = any(&v522);
												if v523 {
													v528 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v429, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v530 = and_r(v507, splat(0xffff));
													v531 = clt_r(v530, splat(512u32 as u32));
													v532 = v531;
													v533 = and_r(v522, v532);
													v538 = lda_u32(add64(v528, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v530.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v533);
													v544 = bsl_r(v522, and_r(v531, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v538.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v530, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v519);
													v547 = v544;
													break 'b90;
												} else {
													v547 = v519;
													break 'b90;
												}
											}
											v549 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v547, splat(1)));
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
									v396 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v393.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v397 = and_r(v394, v396);
									v398 = f32::from_bits(2143289344u32 as u32);
									v399 = bsl_r(v397, splat(v398.to_bits()), v372);
									v400 = bsl_r(v397, splat(v398.to_bits()), v373);
									v401 = orr_r(v371, v397);
									v402 = bic_r(v394, v401);
									v403 = bic_r(v402, v130);
									v404 = any(&v403);
									if v404 {
										v564 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v393, splat((1i64 as i32) as u32)));
										v566 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v370.0[r], v403.0[r])));
										v570 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v403, v564), 8);
										v573 = ((lo::<1, 2>(v570)));
										v574 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v566.0[r], v573.0[r], v400.0[r])));
										v575 = bsl_r(v403, v574, v400);
										v579 = ((lo::<1, 2>(shr64(v570, (32u64 as u32) % 64))));
										v580 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v566.0[r], v579.0[r], v399.0[r])));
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
							v604 = { let v = words1(v602); let l = words1(splat(v603 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v606 = v604;
							v607 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v597.0[r], v606.0[r])));
							v608 = v598;
							v610 = { let v = words1(v608); let l = words1(splat(v603 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v612 = v610;
							v613 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v598.0[r], v612.0[r])));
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
				{ let i = words1(v631); stj_u32(v140, v615, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v636 = add_r(v631, splat(1u32 as u32));
				{ let i = words1(v636); stj_u32(v140, v616, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf7e7eff850f64e(cx: Cx) {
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
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcdf1bbaccbc9393(cx: Cx) {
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v54: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v82: R<1>;
	let mut v72: u32;
	let mut v77: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v91: u32;
	let mut v94: R<1>;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: u16;
	let mut v117: u16;
	let mut v118: u32;
	let mut v120: u32;
	let mut v124: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u64;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: bool;
	let mut v171: u32;
	let mut v180: u32;
	let mut v181: u32;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v164: u32;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: u16;
	let mut v204: i32;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v252: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v298: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<1>;
	let mut v330: R<1>;
	let mut v334: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v344: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: u32;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v374: u32;
	let mut v358: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v427: u32;
	let mut v388: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v431: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v404: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v423: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v443: u64;
	let mut v447: R<1>;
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
		v45 = (((v3 as u64)) as *const u32).read_unaligned();
		v47 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v52 = (v19 != 0);
		if v52 {
			v54 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v58 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v54 >= v58)) {
				return;
			} else {
				v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v68 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v63 >= v68)) {
					return;
				} else {
					v72 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v77 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v72 >= v77)) {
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
		v82 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v52 {
			v87 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v89 = v87.wrapping_mul(v88);
			v93 = v89;
			break 'b12;
		} else {
			v91 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v93 = v91;
			break 'b12;
		}
	}
	v94 = iota(cx.lid0);
	v95 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	if ((v95 >= v45)) {
		return;
	} else {
		v99 = (v95 as u64);
		v100 = v99.wrapping_mul(28u64);
		v101 = v5.wrapping_add(v100);
		v103 = (((v101.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v103 != 0u32)) {
			return;
		} else {
			v108 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v108 == 0u32)) {
				return;
			} else {
				v112 = v4.wrapping_add(v100);
				v113 = (((v101 as u64)) as *const u32).read_unaligned();
				v115 = (v113.wrapping_sub(1u32) as u16);
				v117 = (((v112.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v118 = (v117 as u32);
				v120 = v47.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v124 = v6.wrapping_add((((v95.wrapping_mul(v47) as u64)).wrapping_mul(2u64)));
				v128 = v7.wrapping_add((((v95.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
				v130 = v8.wrapping_add(v99.wrapping_mul(4u64));
				v134 = v9.wrapping_add((((v95.wrapping_mul(v120) as u64)).wrapping_mul(16u64)));
				v136 = (v95.wrapping_mul(v49) as u64);
				v137 = v10.wrapping_add(v136);
				v139 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = v11.wrapping_add((((v139 as u64)).wrapping_mul(40u64)));
				v144 = v13.wrapping_add(v136.wrapping_mul(8u64));
				v149 = v18.wrapping_add((((v118.wrapping_mul(v47).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v151 = { let mut _a = [0u32; 8]; vst1q_u32(_a.as_mut_ptr(), R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v82.0[r], vdupq_n_s32(-3)))).0[0]); splat(_a[0]) };
				v152 = v93.checked_div(8u32).unwrap_or(0);
				v154 = v47.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v155 = (words1(v151)[first(&v2) & 7] as u32);
				if ((v155 < v154)) {
					v158 = v155;
					'l21: loop {
						'b27: {
							'b26: {
								v160 = (((v115 as u32)) != 0u32);
								if v160 {
									v171 = (((v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v171.wrapping_shr(((v158 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v180, v181) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v180, v181) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v183 = v158.wrapping_mul(32u32).wrapping_add(v180);
									v184 = add_r(splat(v183 as u32), v94);
									v185 = clt_r(v184, splat(v47 as u32));
									v186 = v185;
									v187 = bic_r(v2, v186);
									v190 = add64(splat64(v124 as u64), mul64(cat_w(v184, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
									v191 = ld_i16(base_on(&v186, 0u64.wrapping_add((v124 as u64))), ix_on(v186, v184), 2);
									v194 = and_r(bsl_r(v187, splat(0u32 as u32), v191), splat(0xffff));
									if v160 {
										v196 = v194;
										v200 = v196;
										break 'b32;
									} else {
										'b37: {
											v198 = any(&v186);
											if v198 {
												v210 = mul_r(splat(2u32 as u32), v184);
												v214 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v210.0[r], v186.0[r])));
												v215 = v214;
												v216 = and_r(v215, splat((2147483647i64 as i32) as u32));
												v217 = add_r(v210, splat(1u32 as u32));
												v221 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v217.0[r], v186.0[r])));
												v222 = v221;
												v226 = bsl_r(v186, ceq_r(orr_r(v216, and_r(v222, splat((2147483647i64 as i32) as u32))), splat((0i64 as i32) as u32)), v185);
												v229 = v226;
												break 'b37;
											} else {
												v229 = v185;
												break 'b37;
											}
										}
										v230 = v229;
										v231 = bic_r(v2, v230);
										v234 = bsl_r(v231, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v200 = v234;
										break 'b32;
									}
								}
								'b40: {
									v201 = and_r(v200, splat(0xffff));
									v202 = v201;
									v203 = ((-1i64 as i32) as u16);
									v204 = (v203 as i32);
									v207 = and_r(v185, cne_r(v202, splat(v204 as u32)));
									v208 = any(&v207);
									if v208 {
										v238 = add64(splat64(v144 as u64), mul64(cat_w(v201, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
										v239 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v207, v201), 8);
										v241 = ld_u32((0u64.wrapping_add((v144 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v207, v201), 8);
										v242 = ceq_r(v239, splat((-1i64 as i32) as u32));
										v245 = orr_r(v242, ceq_r(v241, splat((-1i64 as i32) as u32)));
										v246 = and_r(v207, v245);
										v247 = bic_r(v207, v245);
										v248 = bsl_r(v246, splat(v203 as u32), v201);
										v249 = any(&v247);
										if v249 {
											'b47: {
												v266 = add64(splat64(v142 as u64), mul64(cat_w(v248, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
												v268 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v247, v248), 40);
												v269 = and_r(v268, splat(65535u32 as u32));
												v270 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v268.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
												v272 = mul64(cat_w(v269, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
												v274 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v269.0[r], v247.0[r])));
												v276 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v15 as u64))) as *const u32, v269.0[r], v247.0[r])));
												v279 = add64(splat64(v14 as u64), mul64(cat_w(v276, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v281 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v269.0[r], v247.0[r])));
												v282 = mul_r(v281, v184);
												v283 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v282.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
												v284 = and_r(v282, splat(31u32 as u32));
												v288 = lda_u32(add64(v279, mul64(cat_w(v283, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v247);
												v289 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v288.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v284.0[r], vdupq_n_u32(31)))))));
												v292 = cgt_r(add_r(v284, v281), splat(32u32 as u32));
												v293 = and_r(v247, v292);
												v298 = lda_u32(add64(v279, mul64(cat_w(add_r(v283, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v293);
												v302 = bsl_r(v293, orr_r(v289, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v298.0[r], vreinterpretq_s32_u32(vandq_u32(sub_r(splat(32u32 as u32), v284).0[r], vdupq_n_u32(31))))))), v289);
												v305 = and_r(v302, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v281.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)));
												v307 = ceq_r(v274, splat(1u32 as u32));
												v308 = bic_r(v247, v307);
												v310 = and_r(cge_r(v305, v270), splat(1));
												v311 = any(&v308);
												if v311 {
													'b49: {
														v315 = ceq_r(v274, splat(2u32 as u32));
														v316 = and_r(v308, v315);
														v317 = bic_r(v308, v315);
														v318 = any(&v316);
														if v318 {
															v330 = ld_u32((0u64.wrapping_add((v142 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v316, v248), 40);
															v334 = add64(splat64(v12 as u64), mul64(cat_w(mul_r(v330, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v336 = and_r(v305, splat(0xffff));
															v337 = clt_r(v336, splat(512u32 as u32));
															v338 = v337;
															v339 = and_r(v316, v338);
															v344 = lda_u32(add64(v334, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v336.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v339);
															v351 = and_r(ceq_r(and_r(v337, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v344.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v336, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
															v354 = v351;
															break 'b49;
														} else {
															v354 = splat(v38 as u32);
															break 'b49;
														}
													}
													v358 = bsl_r(v308, bsl_r(v317, and_r(cne_r(v305, v270), splat(1)), v354), v310);
													v321 = v358;
													break 'b47;
												} else {
													v321 = v310;
													break 'b47;
												}
											}
											v323 = cne_r(v321, R([vdupq_n_u32(0); 1]));
											v324 = bic_r(v247, v323);
											v327 = bsl_r(v247, and_r(bsl_r(v324, v239, v241), splat(0xffff)), v248);
											v252 = v327;
											break 'b40;
										} else {
											v252 = v248;
											break 'b40;
										}
									} else {
										v252 = v201;
										break 'b40;
									}
								}
								'b48: {
									v253 = v252;
									v255 = and_r(v185, cne_r(v253, v202));
									v256 = cne_r(v253, splat(v204 as u32));
									v257 = and_r(v255, v256);
									v261 = and_r(v185, cne_r(v253, v194));
									v262 = any(&v261);
									if v262 {
										stj_u16(v261, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v252.0[r])))))), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(((((v183 as u64).wrapping_add((cx.lid0 as u64))) as u32).wrapping_add(j as u32 * 1) as u64) * 2)) as *mut u8);
										break 'b48;
									} else {
										break 'b48;
									}
								}
								'b54: {
									v365 = and_r(v185, v256);
									v366 = bits(&v365) as u32;
									v367 = (v181 | v366);
									v368 = v257;
									v369 = bits(&v368) as u32;
									v371 = (((v369 as i32)) as u32);
									v372 = (v371.count_ones() as u32);
									v374 = (((v372 as u16)) as u32);
									if ((v374 != 0u32)) {
										'b55: {
											v378 = ceq_r(v94, splat(0u32 as u32));
											v379 = any(&v378);
											if v379 {
												v382 = { let b = bits(&v378); let x = (v374 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v130 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v383 = (words1(v382)[first(&v378) & 7] as u32);
												v384 = bsl_r(v378, splat(v383 as u32), splat(0u32 as u32));
												v387 = v384;
												break 'b55;
											} else {
												v387 = splat(0u32 as u32);
												break 'b55;
											}
										}
										v388 = { let mut _a = [0u32; 8]; vst1q_u32(_a.as_mut_ptr(), v387.0[0]); splat(_a[0]) };
										v394 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v371 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v94, splat(0xffff)).0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v395 = any(&v368);
										if v395 {
											v399 = ld_u8((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v368, v252), 1);
											v400 = v399;
											v401 = add_r(v388, v394);
											v404 = add64(splat64(v134 as u64), mul64(cat_w(v401, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
											{ let i = words1(v401); stj_u32(v368, v184, |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words1(v401); stj_u16(v368, v252, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											{ let i = words1(v401); stj_u16(v368, v400, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v410 = add64(v404, splat64(8u64 as u64));
											v411 = add64(v410, splat64(0u64 as u64));
											v412 = mul_r(splat(2u32 as u32), v184);
											v416 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v412.0[r], v368.0[r])));
											{ let i = words1(v401); stj_u32(v368, v416, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v418 = add64(v410, splat64(4u64 as u64));
											v419 = add_r(v412, splat(1u32 as u32));
											v423 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v149 as u64))) as *const u32, v419.0[r], v368.0[r])));
											{ let i = words1(v401); stj_u32(v368, v423, |j| ((0u64.wrapping_add((v134 as u64)).wrapping_add(8u64).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											break 'b54;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								}
								v427 = v180.wrapping_add(8u32);
								if ((v427 < 32u32)) {
									(v180, v181) = (v427, v367);
									continue 'l26;
								} else {
									'b62: {
										v431 = (v367 == 0u32);
										if v431 {
											v433 = ceq_r(v94, splat(0u32 as u32));
											v436 = v433;
											break 'b62;
										} else {
											v436 = splat(if v431 { u32::MAX } else { 0 });
											break 'b62;
										}
									}
									v437 = v436;
									v438 = any(&v437);
									if v438 {
										v443 = v128.wrapping_add((((v158.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v437); let xs = words1(splat(((!1u32.wrapping_shl(((v158 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v443 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v164 = v158.wrapping_add(v152);
						if ((v164 < v154)) {
							v158 = v164;
							continue 'l21;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

