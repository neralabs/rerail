//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2aff6124105d6a8a(cx: Cx, k: R<1>) {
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
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v170: R<2>;
	let mut v385: R<1>;
	let mut v389: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v401: bool;
	let mut v179: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v655: u32;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v410: R<2>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v658: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v435: bool;
	let mut v421: R<1>;
	let mut v660: u16;
	let mut v661: R<1>;
	let mut v662: R<2>;
	let mut v664: R<1>;
	let mut v665: R<2>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v709: R<1>;
	let mut v712: R<2>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: f32;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v701: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v620: R<1>;
	let mut v625: R<2>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v448: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v457: R<2>;
	let mut v458: u64;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v475: R<2>;
	let mut v477: R<2>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v484: R<1>;
	let mut v489: R<1>;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v559: R<1>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v516: R<1>;
	let mut v521: R<1>;
	let mut v526: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v537: R<1>;
	let mut v542: R<1>;
	let mut v547: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v557: R<1>;
	let mut v652: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v580: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v590: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v232: R<2>;
	let mut v612: u32;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	'b5: {
		v20 = k;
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
		v111 = bsl_r(v20, { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v112 = bsl_r(v20, { let w0 = words1(v110); let w1 = words1(splat(v109 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = bsl_r(v20, { let w0 = words1(v114); let w1 = words1(splat(v117 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
	v131 = and_r(v20, v130);
	v132 = bic_r(v20, v131);
	v133 = any(&v132);
	if v133 {
		'b19: {
			v136 = add_r(mul_r(v120, splat(v66 as u32)), v118);
			v137 = (v68 <= 8u32);
			v140 = and_r(v123, ceq_r(v112, splat(0u32 as u32)));
			v141 = and_r(v132, v140);
			v142 = any(&v141);
			if v142 {
				'b20: {
					if ((0u32 < v68)) {
						v159 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(0u64), v120);
						v162 = v159;
						break 'b20;
					} else {
						v162 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v166 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(32u64), v120);
						v169 = v166;
						break 'b28;
					} else {
						v169 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					v170 = fla((fp as u64).wrapping_add(20224), 4);
					if ((2u32 < v68)) {
						v174 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(64u64), v120);
						v177 = v174;
						break 'b35;
					} else {
						v177 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					{ let v = v177; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v179 = fla((fp as u64).wrapping_add(20480), 4);
					if ((3u32 < v68)) {
						v183 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(96u64), v120);
						v186 = v183;
						break 'b46;
					} else {
						v186 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					{ let v = v186; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					if ((4u32 < v68)) {
						v191 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(128u64), v120);
						v194 = v191;
						break 'b58;
					} else {
						v194 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v198 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(160u64), v120);
						v201 = v198;
						break 'b71;
					} else {
						v201 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v205 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(192u64), v120);
						v208 = v205;
						break 'b83;
					} else {
						v208 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v212 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(224u64), v120);
						v215 = v212;
						break 'b89;
					} else {
						v215 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v218 = bsl_r(v141, orr_r(v162, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
				v220 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
				v223 = bsl_r(v141, orr_r(v219, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v220.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v226 = bsl_r(v141, orr_r(v194, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v201.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v229 = bsl_r(v141, orr_r(v208, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v215.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v137)) {
					'b97: {
						v232 = fla((fp as u64).wrapping_add(21760), 4);
						if ((8u32 < v68)) {
							v237 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(256u64), v120);
							v240 = v237;
							break 'b97;
						} else {
							v240 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						{ let v = v240; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v141, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						if ((9u32 < v68)) {
							v245 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(288u64), v120);
							v248 = v245;
							break 'b100;
						} else {
							v248 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v252 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(320u64), v120);
							v255 = v252;
							break 'b103;
						} else {
							v255 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v259 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(352u64), v120);
							v262 = v259;
							break 'b106;
						} else {
							v262 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v266 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(384u64), v120);
							v269 = v266;
							break 'b109;
						} else {
							v269 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v273 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(416u64), v120);
							v276 = v273;
							break 'b112;
						} else {
							v276 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v280 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(448u64), v120);
							v283 = v280;
							break 'b115;
						} else {
							v283 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v287 = if96515c6933e516a(cx, fp.wrapping_add(25600), v141, v22.wrapping_add(480u64), v120);
							v290 = v287;
							break 'b118;
						} else {
							v290 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v291 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
					v294 = bsl_r(v141, orr_r(v291, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v248.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v297 = bsl_r(v141, orr_r(v255, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v262.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v300 = bsl_r(v141, orr_r(v269, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v276.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v303 = bsl_r(v141, orr_r(v283, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v290.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v218, v223, v226, v229, v294, v297, v300, v303);
					break 'b19;
				} else {
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v218, v223, v226, v229, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v148, v149, v150, v151, v152, v153, v154, v155) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v305 = v148;
				v306 = and_r(v111, splat(0xffff));
				v307 = fla((fp as u64).wrapping_add(25600), 4);
				{ let v = v305; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v309 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
				v310 = v309;
				v311 = v306;
				v312 = { let v = words1(v310); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v314 = v312;
				{ let v = v149; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v317 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
				v319 = { let v = words1(v317); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v321 = v319;
				{ let v = v150; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v324 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
				v326 = { let v = words1(v324); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v328 = v326;
				{ let v = v151; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v331 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
				v333 = { let v = words1(v331); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v335 = v333;
				if ((!v137)) {
					{ let v = v152; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v357 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
					v359 = { let v = words1(v357); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v361 = v359;
					{ let v = v153; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v364 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
					v366 = { let v = words1(v364); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v368 = v366;
					{ let v = v154; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v371 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
					v373 = { let v = words1(v371); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v375 = v373;
					{ let v = v155; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
					v380 = { let v = words1(v378); let l = words1(v311); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v382 = v380;
					(v339, v340, v341, v342, v343, v344, v345, v346) = (v314, v321, v328, v335, v361, v368, v375, v382);
					break 'b27;
				} else {
					(v339, v340, v341, v342, v343, v344, v345, v346) = (v314, v321, v328, v335, v152, v153, v154, v155);
					break 'b27;
				}
			} else {
				(v339, v340, v341, v342, v343, v344, v345, v346) = (v148, v149, v150, v151, v152, v153, v154, v155);
				break 'b27;
			}
		}
		'b34: {
			v347 = fla((fp as u64).wrapping_add(20224), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v349 = fla((fp as u64).wrapping_add(20480), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v351 = v123;
			v352 = and_r(v132, v351);
			v353 = any(&v352);
			if v353 {
				v385 = add_r(v118, splat(1u32 as u32));
				v389 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v385.0[r], v352.0[r])));
				v393 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v352.0[r])));
				v394 = add_r(v393, v112);
				(v398, v399, v400) = (v352, v394, v41);
				'l33: loop {
					v401 = any(&v398);
					if v401 {
						v404 = clt_r(v399, v389);
						v405 = and_r(v398, v404);
						v406 = any(&v405);
						if v406 {
							v410 = mul64(cat_w(v399, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v412 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v399.0[r], v405.0[r])));
							v413 = v412;
							(v416, v417, v418) = (v405, 0u32, v413);
							'l47: loop {
								'b61: {
									v419 = any(&v416);
									if v419 {
										'b66: {
											v435 = (v417 < v70);
											if v435 {
												v440 = bsl_r(v416, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v418.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v435 { u32::MAX } else { 0 }));
												v443 = v440;
												break 'b66;
											} else {
												v443 = splat(if v435 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v444 = v443;
										v445 = and_r(v416, v444);
										v446 = any(&v445);
										if v446 {
											'b84: {
												v448 = fla((fp as u64).wrapping_add(21760), 4);
												{ let v = v418; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v445, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
												v453 = mul_r(v452, splat(2u32 as u32));
												v457 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v445, v453), 8);
												v458 = v27.wrapping_add(8u64);
												v459 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
												v460 = mul_r(v459, splat(2u32 as u32));
												v464 = ld_u64((0u64.wrapping_add((v458 as u64))) as *const u8, ix_on(v445, v460), 8);
												v465 = lo::<1, 2>(v457);
												v467 = lo::<1, 2>(shr64(v457, (32u64 as u32) % 64));
												v468 = lo::<1, 2>(v464);
												v470 = lo::<1, 2>(shr64(v464, (32u64 as u32) % 64));
												v471 = and_r(v465, splat(65535u32 as u32));
												v472 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v465.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v137 {
													v475 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v471; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v445, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v477 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v342; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v445, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v479 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
													v480 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v479.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v484 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v480, splat(0u32 as u32)), splat(1))), v339);
													v489 = orr_r(v484, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v480, splat(1u32 as u32)), splat(1))), v340));
													v494 = orr_r(v489, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v480, splat(2u32 as u32)), splat(1))), v341));
													v497 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v480, splat(3u32 as u32)), splat(1)));
													v498 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
													v500 = orr_r(v494, and_r(v497, v498));
													v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
													v505 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v500.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v501, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v559 = v505;
													break 'b84;
												} else {
													v507 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v471; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v445, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v509 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v342; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v445, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v511 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
													v512 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v511.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v516 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(0u32 as u32)), splat(1))), v339);
													v521 = orr_r(v516, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(1u32 as u32)), splat(1))), v340));
													v526 = orr_r(v521, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(2u32 as u32)), splat(1))), v341));
													v529 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(3u32 as u32)), splat(1)));
													v530 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
													v532 = orr_r(v526, and_r(v529, v530));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(4u32 as u32)), splat(1))), v343));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(5u32 as u32)), splat(1))), v344));
													v547 = orr_r(v542, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(6u32 as u32)), splat(1))), v345));
													v552 = orr_r(v547, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v512, splat(7u32 as u32)), splat(1))), v346));
													v553 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
													v557 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v552.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v553, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v559 = v557;
													break 'b84;
												}
											}
											'b90: {
												v560 = ceq_r(v472, splat(1u32 as u32));
												v561 = clt_r(v559, v467);
												v562 = and_r(v560, splat(1));
												v564 = and_r(v562, and_r(v561, splat(1)));
												v565 = ceq_r(v472, splat(0u32 as u32));
												v566 = ceq_r(v559, v467);
												v567 = and_r(v565, splat(1));
												v571 = cne_r(orr_r(v564, and_r(v567, and_r(v566, splat(1)))), R([vdupq_n_u32(0); 1]));
												v573 = ceq_r(v472, splat(2u32 as u32));
												v574 = and_r(v445, v573);
												v575 = any(&v574);
												if v575 {
													v580 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v467, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v582 = and_r(v559, splat(0xffff));
													v583 = clt_r(v582, splat(512u32 as u32));
													v584 = v583;
													v585 = and_r(v574, v584);
													v590 = lda_u32(add64(v580, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v582.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v585);
													v596 = bsl_r(v574, and_r(v583, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v590.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v582, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v571);
													v599 = v596;
													break 'b90;
												} else {
													v599 = v571;
													break 'b90;
												}
											}
											v601 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v599, splat(1)));
											v602 = and_r(v601, v468);
											v608 = bsl_r(v445, orr_r(v602, and_r(mvn_r(v601), v470)), v418);
											v609 = bic_r(v445, v131);
											v610 = any(&v609);
											if v610 {
												v612 = v417.wrapping_add(1u32);
												(v416, v417, v418) = (v609, v612, v608);
												continue 'l47;
											} else {
												v421 = v608;
												break 'b61;
											}
										} else {
											v421 = v418;
											break 'b61;
										}
									} else {
										v421 = v418;
										break 'b61;
									}
								}
								'b74: {
									v422 = bic_r(v405, v131);
									v423 = v421;
									v425 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v423.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v426 = and_r(v422, v425);
									v427 = f32::from_bits(2143289344u32 as u32);
									{ let v = splat(v427.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v426, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									{ let v = splat(v427.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v426, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v430 = orr_r(v400, v426);
									v431 = bic_r(v422, v430);
									v432 = bic_r(v431, v131);
									v433 = any(&v432);
									if v433 {
										v617 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v423, splat((1i64 as i32) as u32)));
										v618 = fla((fp as u64).wrapping_add(21760), 4);
										v620 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v399.0[r], v432.0[r])));
										{ let v = v620; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v432, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v625 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v432, v617), 8);
										v626 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
										v628 = (lo::<1, 2>(v625));
										v629 = fla((fp as u64).wrapping_add(25600), 4);
										{ let v = v628; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v432, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v631 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
										v632 = v631;
										v633 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
										v634 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v626.0[r], v632.0[r], v633.0[r])));
										{ let v = v634; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v432, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v636 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
										{ let v = ((lo::<1, 2>(shr64(v625, (32u64 as u32) % 64)))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v432, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v641 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
										v642 = v641;
										v643 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
										v644 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v636.0[r], v642.0[r], v643.0[r])));
										{ let v = v644; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v432, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										break 'b74;
									} else {
										break 'b74;
									}
								}
								v648 = bic_r(v405, v430);
								v649 = bic_r(v648, v131);
								v650 = any(&v649);
								if v650 {
									v652 = add_r(v399, splat(v72 as u32));
									(v398, v399, v400) = (v649, v652, v430);
									continue 'l33;
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
			} else {
				break 'b34;
			}
		}
		if v133 {
			'b50: {
				v655 = v72.wrapping_shr(1u32 as u32);
				if v133 {
					if ((v655 > 0u32)) {
						v658 = v655;
						'l55: loop {
							v660 = (v658.wrapping_mul(v109) as u16);
							v661 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
							v662 = fla((fp as u64).wrapping_add(25600), 4);
							{ let v = v661; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v664 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
							v665 = fla((fp as u64).wrapping_add(26624), 4);
							{ let v = v664; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v667 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
							v668 = v667;
							v669 = v668;
							v670 = (v660 as u32);
							v671 = { let v = words1(v669); let l = words1(splat(v670 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v671; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v674 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
							v675 = v674;
							v676 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v676.0[r], v675.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v679 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = v679; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v681 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = v681; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v683 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
							v684 = v683;
							v686 = { let v = words1(v684); let l = words1(splat(v670 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v686; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v689 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
							v690 = v689;
							v691 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v691.0[r], v690.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v132, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							if v133 {
								v701 = v658.wrapping_shr(1u32 as u32);
								if v133 {
									if ((v701 > 0u32)) {
										v658 = v701;
										continue 'l55;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
					} else {
						break 'b50;
					}
				} else {
					break 'b50;
				}
			}
			if v142 {
				v709 = mul_r(splat(2u32 as u32), v136);
				v712 = add64(splat64(v33 as u64), mul64(cat_w(v709, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v713 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v713, v709, v141); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v715 = add_r(v709, splat(1u32 as u32));
				v718 = add64(splat64(v33 as u64), mul64(cat_w(v715, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v719 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v719, v715, v141); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d42498328b07eff(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v79: u64;
	let mut v58: R<1>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v164: u64;
	let mut v165: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v1 = (st.add(16) as *const R<1>).read_unaligned();
	v79 = (st.add(80) as *const u64).read_unaligned();
	v158 = ceq_r(v58, splat(0u32 as u32));
	v159 = and_r(v1, v158);
	v160 = any(&v159);
	if v160 {
		v164 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v165 = v79.wrapping_add(0u64);
		core::ptr::copy((v165 as u64) as *const u8, (v164 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dac65919202a281(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v25 = (((v1 as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v29 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = (v10 != 0);
		if v32 {
			v34 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v38 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v34 >= v38)) {
				return 4294967295;
			} else {
				v43 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v48 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 >= v48)) {
					return 4294967295;
				} else {
					v52 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v57 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 >= v57)) {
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
	'b12: {
		v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v32 {
			v69 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v70 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v71 = v69.wrapping_mul(v70);
			v75 = v71;
			break 'b12;
		} else {
			v73 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v75 = v73;
			break 'b12;
		}
	}
	v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v76 >= v25)) {
		return 4294967295;
	} else {
		v80 = (v76 as u64);
		v81 = v80.wrapping_mul(28u64);
		v82 = v3.wrapping_add(v81);
		v84 = (((v82.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v84 != 0u32)) {
			return 4294967295;
		} else {
			v89 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v89 == 0u32)) {
				return 4294967295;
			} else {
				'b21: {
					v93 = (v63 == 0u32);
					if v93 {
						v95 = ceq_r(v62, splat(0u32 as u32));
						v98 = v95;
						break 'b21;
					} else {
						v98 = splat(if v93 { u32::MAX } else { 0 });
						break 'b21;
					}
				}
				'b24: {
					v99 = v98;
					v100 = any(&v99);
					if v100 {
						(((v9.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v109 = (((v5.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v109 == 0u32)) {
					return 4294967295;
				} else {
					v115 = (((v2.wrapping_add(v81).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v116 = (fp as u64).wrapping_add(12032);
					core::ptr::write_bytes((v116 as u64) as *mut u8, 0, 12);
					core::ptr::write_bytes((v116 as u64) as *mut u8, 0, 8);
					(((v116 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v120 = (fp as u64).wrapping_add(12036);
					(((v120 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v122 = (fp as u64).wrapping_add(12040);
					(((v122 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v124 = v76.wrapping_mul(v29);
					v128 = v6.wrapping_add((((v124.wrapping_mul(v27) as u64)).wrapping_mul(12u64)));
					v129 = (v124 as u64);
					v131 = v7.wrapping_add(v129.wrapping_mul(12u64));
					v135 = v8.wrapping_add((((v124.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
					v137 = v4.wrapping_add(v129.wrapping_mul(2u64));
					v138 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v139 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v138.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v141 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v138, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v109)) {
						v144 = v63;
						(st.add(560) as *mut u32).write_unaligned(v31);
						(st.add(576) as *mut u32).write_unaligned(v75);
						(st.add(592) as *mut u32).write_unaligned(v109);
						(st.add(608) as *mut u32).write_unaligned(v115);
						(st.add(624) as *mut u64).write_unaligned(v116);
						(st.add(640) as *mut u64).write_unaligned(v128);
						(st.add(656) as *mut u64).write_unaligned(v131);
						(st.add(672) as *mut u64).write_unaligned(v135);
						(st.add(688) as *mut u64).write_unaligned(v137);
						(st.add(704) as *mut R<1>).write_unaligned(v139);
						(st.add(768) as *mut R<1>).write_unaligned(v141);
						(st.add(832) as *mut u32).write_unaligned(v144);
						return 1;
					} else {
						return 4294967295;
					}
				}
			}
		}
	}
}

/// `markCodesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fece97d5ed5f6e2(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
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
		v53 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v47.0[r])));
		v55 = clt_r(v53, splat(v12 as u32));
		v56 = bic_r(v47, v55);
		v57 = bsl_r(v56, splat(v12 as u32), v53);
		{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(1u32 as u32), v57, v47); for r in 0..1 { scatter_u32((0u64.wrapping_add((v4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3106f6a357f36917(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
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
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v25 = (((v1 as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v29 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = (v10 != 0);
		if v32 {
			v34 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v38 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v34 >= v38)) {
				return 4294967295;
			} else {
				v43 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v48 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 >= v48)) {
					return 4294967295;
				} else {
					v52 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v57 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 >= v57)) {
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
	'b12: {
		v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v32 {
			v69 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v70 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v71 = v69.wrapping_mul(v70);
			v75 = v71;
			break 'b12;
		} else {
			v73 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v75 = v73;
			break 'b12;
		}
	}
	v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v76 >= v25)) {
		return 4294967295;
	} else {
		v80 = (v76 as u64);
		v81 = v80.wrapping_mul(28u64);
		v82 = v3.wrapping_add(v81);
		v84 = (((v82.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v84 != 0u32)) {
			return 4294967295;
		} else {
			v89 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v89 == 0u32)) {
				return 4294967295;
			} else {
				'b21: {
					v93 = (v63 == 0u32);
					if v93 {
						v95 = ceq_r(v62, splat(0u32 as u32));
						v98 = v95;
						break 'b21;
					} else {
						v98 = splat(if v93 { u32::MAX } else { 0 });
						break 'b21;
					}
				}
				'b24: {
					v99 = v98;
					v100 = and_r(v0, v99);
					v101 = any(&v100);
					if v101 {
						(((v9.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v110 = (((v5.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v110 == 0u32)) {
					return 4294967295;
				} else {
					v116 = (((v2.wrapping_add(v81).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(12032);
					core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 12);
					core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 8);
					(((v117 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v121 = (fp as u64).wrapping_add(12036);
					(((v121 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v123 = (fp as u64).wrapping_add(12040);
					(((v123 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v125 = v76.wrapping_mul(v29);
					v129 = v6.wrapping_add((((v125.wrapping_mul(v27) as u64)).wrapping_mul(12u64)));
					v130 = (v125 as u64);
					v132 = v7.wrapping_add(v130.wrapping_mul(12u64));
					v136 = v8.wrapping_add((((v125.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
					v138 = v4.wrapping_add(v130.wrapping_mul(2u64));
					v139 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v140 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v142 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v139, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v110)) {
						v145 = v63;
						(st.add(16) as *mut R<1>).write_unaligned(v0);
						(st.add(80) as *mut u32).write_unaligned(v31);
						(st.add(96) as *mut u32).write_unaligned(v75);
						(st.add(112) as *mut u32).write_unaligned(v110);
						(st.add(128) as *mut u32).write_unaligned(v116);
						(st.add(144) as *mut u64).write_unaligned(v117);
						(st.add(160) as *mut u64).write_unaligned(v129);
						(st.add(176) as *mut u64).write_unaligned(v132);
						(st.add(192) as *mut u64).write_unaligned(v136);
						(st.add(208) as *mut u64).write_unaligned(v138);
						(st.add(224) as *mut R<1>).write_unaligned(v140);
						(st.add(288) as *mut R<1>).write_unaligned(v142);
						(st.add(352) as *mut u32).write_unaligned(v145);
						return 1;
					} else {
						return 4294967295;
					}
				}
			}
		}
	}
}

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3207181bb4819614(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v53 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v47.0[r])));
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v58.0[r], v47.0[r])));
		{ let v: R<1> = v62; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v47.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `clearBucketsBatchKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i331ed71e211676d9(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i2dac65919202a281(cx, st),
		1 => ic5f73a8bc99a9919(cx, st),
		2 => i89fb951cf827eaab(cx, st),
		3 => i5b9268455e3c3601(cx, st),
		_ => 4294967295,
	}
}

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i369e594275a60c5e(cx: Cx) {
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
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v169: R<2>;
	let mut v384: R<1>;
	let mut v388: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v400: bool;
	let mut v178: R<2>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v654: u32;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v657: u32;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v434: bool;
	let mut v420: R<1>;
	let mut v659: u16;
	let mut v660: R<1>;
	let mut v661: R<2>;
	let mut v663: R<1>;
	let mut v664: R<2>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: u32;
	let mut v670: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v678: R<1>;
	let mut v680: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v708: R<1>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v717: R<2>;
	let mut v718: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: f32;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v700: u32;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v619: R<1>;
	let mut v624: R<2>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v628: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v447: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v456: R<2>;
	let mut v457: u64;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v474: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v483: R<1>;
	let mut v488: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v504: R<1>;
	let mut v558: R<1>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v515: R<1>;
	let mut v520: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v536: R<1>;
	let mut v541: R<1>;
	let mut v546: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v556: R<1>;
	let mut v651: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v579: R<2>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v589: R<1>;
	let mut v595: R<1>;
	let mut v598: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v231: R<2>;
	let mut v611: u32;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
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
						v158 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(0u64), v120);
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v165 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(32u64), v120);
						v168 = v165;
						break 'b28;
					} else {
						v168 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					v169 = fla((fp as u64).wrapping_add(20224), 4);
					if ((2u32 < v68)) {
						v173 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(64u64), v120);
						v176 = v173;
						break 'b35;
					} else {
						v176 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					{ let v = v176; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v178 = fla((fp as u64).wrapping_add(20480), 4);
					if ((3u32 < v68)) {
						v182 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(96u64), v120);
						v185 = v182;
						break 'b46;
					} else {
						v185 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					{ let v = v185; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					if ((4u32 < v68)) {
						v190 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(128u64), v120);
						v193 = v190;
						break 'b58;
					} else {
						v193 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v197 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(160u64), v120);
						v200 = v197;
						break 'b71;
					} else {
						v200 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v204 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(192u64), v120);
						v207 = v204;
						break 'b83;
					} else {
						v207 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v211 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(224u64), v120);
						v214 = v211;
						break 'b89;
					} else {
						v214 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v217 = bsl_r(v140, orr_r(v161, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v168.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v218 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
				v219 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
				v222 = bsl_r(v140, orr_r(v218, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v219.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v225 = bsl_r(v140, orr_r(v193, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v200.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v228 = bsl_r(v140, orr_r(v207, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v214.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v136)) {
					'b97: {
						v231 = fla((fp as u64).wrapping_add(21760), 4);
						if ((8u32 < v68)) {
							v236 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(256u64), v120);
							v239 = v236;
							break 'b97;
						} else {
							v239 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						{ let v = v239; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v140, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						if ((9u32 < v68)) {
							v244 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(288u64), v120);
							v247 = v244;
							break 'b100;
						} else {
							v247 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v251 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(320u64), v120);
							v254 = v251;
							break 'b103;
						} else {
							v254 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v258 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(352u64), v120);
							v261 = v258;
							break 'b106;
						} else {
							v261 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v265 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(384u64), v120);
							v268 = v265;
							break 'b109;
						} else {
							v268 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v272 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(416u64), v120);
							v275 = v272;
							break 'b112;
						} else {
							v275 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v279 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(448u64), v120);
							v282 = v279;
							break 'b115;
						} else {
							v282 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v286 = if96515c6933e516a(cx, fp.wrapping_add(25600), v140, v22.wrapping_add(480u64), v120);
							v289 = v286;
							break 'b118;
						} else {
							v289 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v290 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
					v293 = bsl_r(v140, orr_r(v290, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v247.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v296 = bsl_r(v140, orr_r(v254, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v299 = bsl_r(v140, orr_r(v268, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v275.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v302 = bsl_r(v140, orr_r(v282, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v289.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v217, v222, v225, v228, v293, v296, v299, v302);
					break 'b19;
				} else {
					(v147, v148, v149, v150, v151, v152, v153, v154) = (v217, v222, v225, v228, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v147, v148, v149, v150, v151, v152, v153, v154) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v304 = v147;
				v305 = and_r(v111, splat(0xffff));
				v306 = fla((fp as u64).wrapping_add(25600), 4);
				{ let v = v304; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v308 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
				v309 = v308;
				v310 = v305;
				v311 = { let v = words1(v309); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v313 = v311;
				{ let v = v148; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v316 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
				v318 = { let v = words1(v316); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v320 = v318;
				{ let v = v149; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v323 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
				v325 = { let v = words1(v323); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v327 = v325;
				{ let v = v150; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v330 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
				v332 = { let v = words1(v330); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v334 = v332;
				if ((!v136)) {
					{ let v = v151; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v356 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
					v358 = { let v = words1(v356); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v360 = v358;
					{ let v = v152; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v363 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
					v365 = { let v = words1(v363); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v367 = v365;
					{ let v = v153; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v370 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
					v372 = { let v = words1(v370); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v374 = v372;
					{ let v = v154; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v377 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
					v379 = { let v = words1(v377); let l = words1(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v381 = v379;
					(v338, v339, v340, v341, v342, v343, v344, v345) = (v313, v320, v327, v334, v360, v367, v374, v381);
					break 'b27;
				} else {
					(v338, v339, v340, v341, v342, v343, v344, v345) = (v313, v320, v327, v334, v151, v152, v153, v154);
					break 'b27;
				}
			} else {
				(v338, v339, v340, v341, v342, v343, v344, v345) = (v147, v148, v149, v150, v151, v152, v153, v154);
				break 'b27;
			}
		}
		'b34: {
			v346 = fla((fp as u64).wrapping_add(20224), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v348 = fla((fp as u64).wrapping_add(20480), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v350 = v123;
			v351 = and_r(v131, v350);
			v352 = any(&v351);
			if v352 {
				v384 = add_r(v118, splat(1u32 as u32));
				v388 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v384.0[r], v351.0[r])));
				v392 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v351.0[r])));
				v393 = add_r(v392, v112);
				(v397, v398, v399) = (v351, v393, v41);
				'l33: loop {
					v400 = any(&v397);
					if v400 {
						v403 = clt_r(v398, v388);
						v404 = and_r(v397, v403);
						v405 = any(&v404);
						if v405 {
							v409 = mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v411 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v398.0[r], v404.0[r])));
							v412 = v411;
							(v415, v416, v417) = (v404, 0u32, v412);
							'l47: loop {
								'b61: {
									v418 = any(&v415);
									if v418 {
										'b66: {
											v434 = (v416 < v70);
											if v434 {
												v439 = bsl_r(v415, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v417.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v434 { u32::MAX } else { 0 }));
												v442 = v439;
												break 'b66;
											} else {
												v442 = splat(if v434 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v443 = v442;
										v444 = and_r(v415, v443);
										v445 = any(&v444);
										if v445 {
											'b84: {
												v447 = fla((fp as u64).wrapping_add(21760), 4);
												{ let v = v417; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v451 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
												v452 = mul_r(v451, splat(2u32 as u32));
												v456 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v444, v452), 8);
												v457 = v27.wrapping_add(8u64);
												v458 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
												v459 = mul_r(v458, splat(2u32 as u32));
												v463 = ld_u64((0u64.wrapping_add((v457 as u64))) as *const u8, ix_on(v444, v459), 8);
												v464 = lo::<1, 2>(v456);
												v466 = lo::<1, 2>(shr64(v456, (32u64 as u32) % 64));
												v467 = lo::<1, 2>(v463);
												v469 = lo::<1, 2>(shr64(v463, (32u64 as u32) % 64));
												v470 = and_r(v464, splat(65535u32 as u32));
												v471 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v464.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v136 {
													v474 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v470; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v476 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v341; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v478 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
													v479 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v478.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v483 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(0u32 as u32)), splat(1))), v338);
													v488 = orr_r(v483, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(1u32 as u32)), splat(1))), v339));
													v493 = orr_r(v488, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(2u32 as u32)), splat(1))), v340));
													v496 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v479, splat(3u32 as u32)), splat(1)));
													v497 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
													v499 = orr_r(v493, and_r(v496, v497));
													v500 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
													v504 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v499.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v500, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v558 = v504;
													break 'b84;
												} else {
													v506 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v470; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v508 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v341; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v444, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
													v510 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
													v511 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v510.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v515 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(0u32 as u32)), splat(1))), v338);
													v520 = orr_r(v515, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(1u32 as u32)), splat(1))), v339));
													v525 = orr_r(v520, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(2u32 as u32)), splat(1))), v340));
													v528 = sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(3u32 as u32)), splat(1)));
													v529 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
													v531 = orr_r(v525, and_r(v528, v529));
													v536 = orr_r(v531, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(4u32 as u32)), splat(1))), v342));
													v541 = orr_r(v536, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(5u32 as u32)), splat(1))), v343));
													v546 = orr_r(v541, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(6u32 as u32)), splat(1))), v344));
													v551 = orr_r(v546, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(7u32 as u32)), splat(1))), v345));
													v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
													v556 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v551.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v552, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v558 = v556;
													break 'b84;
												}
											}
											'b90: {
												v559 = ceq_r(v471, splat(1u32 as u32));
												v560 = clt_r(v558, v466);
												v561 = and_r(v559, splat(1));
												v563 = and_r(v561, and_r(v560, splat(1)));
												v564 = ceq_r(v471, splat(0u32 as u32));
												v565 = ceq_r(v558, v466);
												v566 = and_r(v564, splat(1));
												v570 = cne_r(orr_r(v563, and_r(v566, and_r(v565, splat(1)))), R([vdupq_n_u32(0); 1]));
												v572 = ceq_r(v471, splat(2u32 as u32));
												v573 = and_r(v444, v572);
												v574 = any(&v573);
												if v574 {
													v579 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v466, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v581 = and_r(v558, splat(0xffff));
													v582 = clt_r(v581, splat(512u32 as u32));
													v583 = v582;
													v584 = and_r(v573, v583);
													v589 = lda_u32(add64(v579, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v581.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v584);
													v595 = bsl_r(v573, and_r(v582, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v589.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v581, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v570);
													v598 = v595;
													break 'b90;
												} else {
													v598 = v570;
													break 'b90;
												}
											}
											v600 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v598, splat(1)));
											v601 = and_r(v600, v467);
											v607 = bsl_r(v444, orr_r(v601, and_r(mvn_r(v600), v469)), v417);
											v608 = bic_r(v444, v130);
											v609 = any(&v608);
											if v609 {
												v611 = v416.wrapping_add(1u32);
												(v415, v416, v417) = (v608, v611, v607);
												continue 'l47;
											} else {
												v420 = v607;
												break 'b61;
											}
										} else {
											v420 = v417;
											break 'b61;
										}
									} else {
										v420 = v417;
										break 'b61;
									}
								}
								'b74: {
									v421 = bic_r(v404, v130);
									v422 = v420;
									v424 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v422.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v425 = and_r(v421, v424);
									v426 = f32::from_bits(2143289344u32 as u32);
									{ let v = splat(v426.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v425, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									{ let v = splat(v426.to_bits()); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v425, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									v429 = orr_r(v399, v425);
									v430 = bic_r(v421, v429);
									v431 = bic_r(v430, v130);
									v432 = any(&v431);
									if v432 {
										v616 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v422, splat((1i64 as i32) as u32)));
										v617 = fla((fp as u64).wrapping_add(21760), 4);
										v619 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v398.0[r], v431.0[r])));
										{ let v = v619; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v624 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v431, v616), 8);
										v625 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
										v627 = (lo::<1, 2>(v624));
										v628 = fla((fp as u64).wrapping_add(25600), 4);
										{ let v = v627; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v630 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
										v631 = v630;
										v632 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
										v633 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v625.0[r], v631.0[r], v632.0[r])));
										{ let v = v633; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v635 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r))));
										{ let v = ((lo::<1, 2>(shr64(v624, (32u64 as u32) % 64)))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										v640 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
										v641 = v640;
										v642 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
										v643 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v635.0[r], v641.0[r], v642.0[r])));
										{ let v = v643; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v431, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
										break 'b74;
									} else {
										break 'b74;
									}
								}
								v647 = bic_r(v404, v429);
								v648 = bic_r(v647, v130);
								v649 = any(&v648);
								if v649 {
									v651 = add_r(v398, splat(v72 as u32));
									(v397, v398, v399) = (v648, v651, v429);
									continue 'l33;
								} else {
									break 'b34;
								}
							}
						} else {
							break 'b34;
						}
					} else {
						break 'b34;
					}
				}
			} else {
				break 'b34;
			}
		}
		if v132 {
			'b50: {
				v654 = v72.wrapping_shr(1u32 as u32);
				if v132 {
					if ((v654 > 0u32)) {
						v657 = v654;
						'l55: loop {
							v659 = (v657.wrapping_mul(v109) as u16);
							v660 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
							v661 = fla((fp as u64).wrapping_add(25600), 4);
							{ let v = v660; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v663 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
							v664 = fla((fp as u64).wrapping_add(26624), 4);
							{ let v = v663; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v666 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
							v667 = v666;
							v668 = v667;
							v669 = (v659 as u32);
							v670 = { let v = words1(v668); let l = words1(splat(v669 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v670; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v673 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
							v674 = v673;
							v675 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v675.0[r], v674.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v678 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = v678; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v680 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = v680; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v682 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
							v683 = v682;
							v685 = { let v = words1(v683); let l = words1(splat(v669 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							{ let v = v685; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v688 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(16 * r))));
							v689 = v688;
							v690 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
							{ let v = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v690.0[r], v689.0[r]))); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v131, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							if v132 {
								v700 = v657.wrapping_shr(1u32 as u32);
								if v132 {
									if ((v700 > 0u32)) {
										v657 = v700;
										continue 'l55;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
					} else {
						break 'b50;
					}
				} else {
					break 'b50;
				}
			}
			if v141 {
				v708 = mul_r(splat(2u32 as u32), v135);
				v711 = add64(splat64(v33 as u64), mul64(cat_w(v708, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v712 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v712, v708, v140); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v714 = add_r(v708, splat(1u32 as u32));
				v717 = add64(splat64(v33 as u64), mul64(cat_w(v714, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v718 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v718, v714, v140); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i373e26b8023ac1b0(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	'b5: {
		v1 = k;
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
	v47 = and_r(v1, v46);
	v48 = bic_r(v1, v47);
	v49 = any(&v48);
	if v49 {
		v52 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v54 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v48.0[r])));
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r])));
		{ let v: R<1> = v63; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

