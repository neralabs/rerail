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
pub(super) unsafe fn i653bead061bc1291(cx: Cx, k: R<1>) {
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
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v355: R<1>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v375: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v594: u32;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v391: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v392: bool;
	let mut v597: u32;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v407: bool;
	let mut v394: R<1>;
	let mut v601: u16;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: u32;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v632: R<1>;
	let mut v637: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: f32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v624: u32;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v571: R<2>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v420: R<1>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v427: R<2>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: bool;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v447: R<1>;
	let mut v452: R<1>;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v508: R<1>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v472: R<1>;
	let mut v477: R<1>;
	let mut v482: R<1>;
	let mut v487: R<1>;
	let mut v492: R<1>;
	let mut v497: R<1>;
	let mut v502: R<1>;
	let mut v506: R<1>;
	let mut v591: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v529: R<2>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v539: R<1>;
	let mut v545: R<1>;
	let mut v548: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v560: u32;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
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
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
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
						v159 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(0u64), v120);
						v162 = v159;
						break 'b20;
					} else {
						v162 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v166 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(32u64), v120);
						v169 = v166;
						break 'b28;
					} else {
						v169 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					if ((2u32 < v68)) {
						v173 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(64u64), v120);
						v176 = v173;
						break 'b35;
					} else {
						v176 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					if ((3u32 < v68)) {
						v180 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(96u64), v120);
						v183 = v180;
						break 'b46;
					} else {
						v183 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					if ((4u32 < v68)) {
						v187 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(128u64), v120);
						v190 = v187;
						break 'b58;
					} else {
						v190 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v194 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(160u64), v120);
						v197 = v194;
						break 'b71;
					} else {
						v197 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v201 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(192u64), v120);
						v204 = v201;
						break 'b83;
					} else {
						v204 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v208 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(224u64), v120);
						v211 = v208;
						break 'b89;
					} else {
						v211 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v214 = bsl_r(v141, orr_r(v162, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v217 = bsl_r(v141, orr_r(v176, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v183.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v220 = bsl_r(v141, orr_r(v190, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v197.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v223 = bsl_r(v141, orr_r(v204, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v211.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v137)) {
					'b97: {
						if ((8u32 < v68)) {
							v230 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(256u64), v120);
							v233 = v230;
							break 'b97;
						} else {
							v233 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						if ((9u32 < v68)) {
							v237 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(288u64), v120);
							v240 = v237;
							break 'b100;
						} else {
							v240 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v244 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(320u64), v120);
							v247 = v244;
							break 'b103;
						} else {
							v247 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v251 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(352u64), v120);
							v254 = v251;
							break 'b106;
						} else {
							v254 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v258 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(384u64), v120);
							v261 = v258;
							break 'b109;
						} else {
							v261 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v265 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(416u64), v120);
							v268 = v265;
							break 'b112;
						} else {
							v268 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v272 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(448u64), v120);
							v275 = v272;
							break 'b115;
						} else {
							v275 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v279 = i73bb1f064b91ec6f(cx, fp.wrapping_add(29696), v141, v22.wrapping_add(480u64), v120);
							v282 = v279;
							break 'b118;
						} else {
							v282 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v285 = bsl_r(v141, orr_r(v233, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v240.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v288 = bsl_r(v141, orr_r(v247, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v254.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v291 = bsl_r(v141, orr_r(v261, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v294 = bsl_r(v141, orr_r(v275, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v282.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v214, v217, v220, v223, v285, v288, v291, v294);
					break 'b19;
				} else {
					(v148, v149, v150, v151, v152, v153, v154, v155) = (v214, v217, v220, v223, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b19;
				}
			} else {
				(v148, v149, v150, v151, v152, v153, v154, v155) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b27: {
			if ((v72 > 1u32)) {
				v296 = v148;
				v297 = and_r(v111, splat(0xffff));
				v298 = v296;
				v299 = v297;
				v300 = { let v = words1(v298); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v302 = v300;
				v305 = { let v = words1(v149); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v307 = v305;
				v310 = { let v = words1(v150); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v312 = v310;
				v315 = { let v = words1(v151); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
				v317 = v315;
				if ((!v137)) {
					v335 = { let v = words1(v152); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v337 = v335;
					v340 = { let v = words1(v153); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v342 = v340;
					v345 = { let v = words1(v154); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v347 = v345;
					v350 = { let v = words1(v155); let l = words1(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v352 = v350;
					(v321, v322, v323, v324, v325, v326, v327, v328) = (v302, v307, v312, v317, v337, v342, v347, v352);
					break 'b27;
				} else {
					(v321, v322, v323, v324, v325, v326, v327, v328) = (v302, v307, v312, v317, v152, v153, v154, v155);
					break 'b27;
				}
			} else {
				(v321, v322, v323, v324, v325, v326, v327, v328) = (v148, v149, v150, v151, v152, v153, v154, v155);
				break 'b27;
			}
		}
		'b34: {
			v329 = v123;
			v330 = and_r(v132, v329);
			v331 = any(&v330);
			if v331 {
				v355 = add_r(v118, splat(1u32 as u32));
				v359 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v355.0[r], v330.0[r])));
				v363 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v118.0[r], v330.0[r])));
				v364 = add_r(v363, v112);
				(v370, v371, v372, v373, v374) = (v330, v364, v41, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l33: loop {
					v375 = any(&v370);
					if v375 {
						v378 = clt_r(v371, v359);
						v379 = and_r(v370, v378);
						v380 = any(&v379);
						if v380 {
							v384 = mul64(cat_w(v371, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v386 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v371.0[r], v379.0[r])));
							(v389, v390, v391) = (v379, 0u32, v386);
							'l47: loop {
								'b61: {
									v392 = any(&v389);
									if v392 {
										'b66: {
											v407 = (v390 < v70);
											if v407 {
												v411 = bsl_r(v389, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v391.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v407 { u32::MAX } else { 0 }));
												v414 = v411;
												break 'b66;
											} else {
												v414 = splat(if v407 { u32::MAX } else { 0 });
												break 'b66;
											}
										}
										v415 = v414;
										v416 = and_r(v389, v415);
										v417 = any(&v416);
										if v417 {
											'b84: {
												v420 = mul_r(v391, splat(2u32 as u32));
												v422 = mul64(cat_w(v420, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
												v424 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v416, v420), 8);
												v425 = v27.wrapping_add(8u64);
												v427 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v420), 8);
												v428 = lo::<1, 2>(v424);
												v430 = lo::<1, 2>(shr64(v424, (32u64 as u32) % 64));
												v431 = lo::<1, 2>(v427);
												v433 = lo::<1, 2>(shr64(v427, (32u64 as u32) % 64));
												v434 = and_r(v428, splat(65535u32 as u32));
												v435 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v137 {
													v438 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v434.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v442 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v438, splat(0u32 as u32)), splat(1))), v321);
													v447 = orr_r(v442, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v438, splat(1u32 as u32)), splat(1))), v322));
													v452 = orr_r(v447, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v438, splat(2u32 as u32)), splat(1))), v323));
													v457 = orr_r(v452, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v438, splat(3u32 as u32)), splat(1))), v324));
													v461 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v457.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v434, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v508 = v461;
													break 'b84;
												} else {
													v463 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v434.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v467 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(0u32 as u32)), splat(1))), v321);
													v472 = orr_r(v467, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(1u32 as u32)), splat(1))), v322));
													v477 = orr_r(v472, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(2u32 as u32)), splat(1))), v323));
													v482 = orr_r(v477, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(3u32 as u32)), splat(1))), v324));
													v487 = orr_r(v482, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(4u32 as u32)), splat(1))), v325));
													v492 = orr_r(v487, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(5u32 as u32)), splat(1))), v326));
													v497 = orr_r(v492, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(6u32 as u32)), splat(1))), v327));
													v502 = orr_r(v497, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v463, splat(7u32 as u32)), splat(1))), v328));
													v506 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v502.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v434, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v508 = v506;
													break 'b84;
												}
											}
											'b90: {
												v509 = ceq_r(v435, splat(1u32 as u32));
												v510 = clt_r(v508, v430);
												v511 = and_r(v509, splat(1));
												v513 = and_r(v511, and_r(v510, splat(1)));
												v514 = ceq_r(v435, splat(0u32 as u32));
												v515 = ceq_r(v508, v430);
												v516 = and_r(v514, splat(1));
												v520 = cne_r(orr_r(v513, and_r(v516, and_r(v515, splat(1)))), R([vdupq_n_u32(0); 1]));
												v522 = ceq_r(v435, splat(2u32 as u32));
												v523 = and_r(v416, v522);
												v524 = any(&v523);
												if v524 {
													v529 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v430, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v531 = and_r(v508, splat(0xffff));
													v532 = clt_r(v531, splat(512u32 as u32));
													v533 = v532;
													v534 = and_r(v523, v533);
													v539 = lda_u32(add64(v529, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v531.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v534);
													v545 = bsl_r(v523, and_r(v532, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v539.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v531, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v520);
													v548 = v545;
													break 'b90;
												} else {
													v548 = v520;
													break 'b90;
												}
											}
											v550 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v548, splat(1)));
											v551 = and_r(v550, v431);
											v556 = bsl_r(v416, orr_r(v551, and_r(mvn_r(v550), v433)), v391);
											v557 = bic_r(v416, v131);
											v558 = any(&v557);
											if v558 {
												v560 = v390.wrapping_add(1u32);
												(v389, v390, v391) = (v557, v560, v556);
												continue 'l47;
											} else {
												v394 = v556;
												break 'b61;
											}
										} else {
											v394 = v391;
											break 'b61;
										}
									} else {
										v394 = v391;
										break 'b61;
									}
								}
								'b74: {
									v395 = bic_r(v379, v131);
									v397 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v394.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v398 = and_r(v395, v397);
									v399 = f32::from_bits(2143289344u32 as u32);
									v400 = bsl_r(v398, splat(v399.to_bits()), v373);
									v401 = bsl_r(v398, splat(v399.to_bits()), v374);
									v402 = orr_r(v372, v398);
									v403 = bic_r(v395, v402);
									v404 = bic_r(v403, v131);
									v405 = any(&v404);
									if v405 {
										v565 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v394, splat((1i64 as i32) as u32)));
										v567 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v371.0[r], v404.0[r])));
										v571 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v404, v565), 8);
										v574 = ((lo::<1, 2>(v571)));
										v575 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v567.0[r], v574.0[r], v401.0[r])));
										v576 = bsl_r(v404, v575, v401);
										v580 = ((lo::<1, 2>(shr64(v571, (32u64 as u32) % 64))));
										v581 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v567.0[r], v580.0[r], v400.0[r])));
										v582 = bsl_r(v404, v581, v400);
										(v585, v586) = (v582, v576);
										break 'b74;
									} else {
										(v585, v586) = (v400, v401);
										break 'b74;
									}
								}
								v587 = bic_r(v379, v402);
								v588 = bic_r(v587, v131);
								v589 = any(&v588);
								if v589 {
									v591 = add_r(v371, splat(v72 as u32));
									(v370, v371, v372, v373, v374) = (v588, v591, v402, v585, v586);
									continue 'l33;
								} else {
									(v367, v368) = (v586, v585);
									break 'b34;
								}
							}
						} else {
							(v367, v368) = (v374, v373);
							break 'b34;
						}
					} else {
						(v367, v368) = (v374, v373);
						break 'b34;
					}
				}
			} else {
				(v367, v368) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b34;
			}
		}
		if v133 {
			'b50: {
				v594 = v72.wrapping_shr(1u32 as u32);
				if v133 {
					if ((v594 > 0u32)) {
						(v597, v598, v599) = (v594, v367, v368);
						'l55: loop {
							v601 = (v597.wrapping_mul(v109) as u16);
							v602 = v598;
							v603 = v602;
							v604 = (v601 as u32);
							v605 = { let v = words1(v603); let l = words1(splat(v604 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v607 = v605;
							v608 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v598.0[r], v607.0[r])));
							v609 = v599;
							v611 = { let v = words1(v609); let l = words1(splat(v604 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v613 = v611;
							v614 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v599.0[r], v613.0[r])));
							if v133 {
								v624 = v597.wrapping_shr(1u32 as u32);
								if v133 {
									if ((v624 > 0u32)) {
										(v597, v598, v599) = (v624, v608, v614);
										continue 'l55;
									} else {
										(v616, v617) = (v608, v614);
										break 'b50;
									}
								} else {
									(v616, v617) = (v608, v614);
									break 'b50;
								}
							} else {
								(v616, v617) = (v608, v614);
								break 'b50;
							}
						}
					} else {
						(v616, v617) = (v367, v368);
						break 'b50;
					}
				} else {
					(v616, v617) = (v367, v368);
					break 'b50;
				}
			}
			if v142 {
				v632 = mul_r(splat(2u32 as u32), v136);
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v616, v632, v141); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v637 = add_r(v632, splat(1u32 as u32));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v617, v637, v141); for r in 0..1 { scatter_u32((0u64.wrapping_add((v33 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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

/// `emitFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i722bb0850bead98f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v6: R<1>;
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v55: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v79: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: i32;
	let mut v122: f32;
	let mut v123: u64;
	let mut v124: i32;
	let mut v126: f32;
	let mut v127: f32;
	let mut v128: u32;
	let mut v132: u64;
	let mut v135: u32;
	let mut v140: u64;
	let mut v143: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: i32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: u8;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u8;
	let mut v184: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v193: i16;
	let mut v197: u32;
	let mut v199: u16;
	let mut v202: u8;
	let mut v205: u8;
	let mut v206: u64;
	let mut v207: i16;
	let mut v208: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u32;
	let mut v259: u32;
	let mut v230: u32;
	let mut v231: u32;
	let mut v427: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v433: u32;
	let mut v435: u64;
	let mut v437: u64;
	let mut v439: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: u32;
	let mut v217: i32;
	let mut v218: u32;
	let mut v263: u64;
	let mut v268: u32;
	let mut v270: u32;
	let mut v232: u32;
	let mut v233: u32;
	let mut v234: u32;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u64;
	let mut v243: u64;
	let mut v245: u64;
	let mut v247: u64;
	let mut v249: u64;
	let mut v253: u64;
	let mut v443: u64;
	let mut v444: i16;
	let mut v461: bool;
	let mut v462: u32;
	let mut v274: u32;
	let mut v276: i32;
	let mut v288: i32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v284: u8;
	let mut v449: u64;
	let mut v452: u64;
	let mut v454: i16;
	let mut v455: u32;
	let mut v456: u64;
	let mut v457: u32;
	let mut v290: u64;
	let mut v292: u64;
	let mut v294: u32;
	let mut v300: u64;
	let mut v307: u64;
	let mut v464: u32;
	let mut v465: i16;
	let mut v467: u32;
	let mut v470: u64;
	let mut v471: u64;
	let mut v473: u64;
	let mut v474: u32;
	let mut v516: u64;
	let mut v517: u64;
	let mut v522: u64;
	let mut v527: u32;
	let mut v529: u32;
	let mut v530: u32;
	let mut v531: u32;
	let mut v532: u64;
	let mut v533: i32;
	let mut v535: f32;
	let mut v536: u64;
	let mut v537: i32;
	let mut v539: f32;
	let mut v540: f32;
	let mut v541: u32;
	let mut v544: u64;
	let mut v550: u64;
	let mut v556: u64;
	let mut v311: i16;
	let mut v328: bool;
	let mut v329: u32;
	let mut v479: u64;
	let mut v480: i16;
	let mut v316: u64;
	let mut v319: u64;
	let mut v321: i16;
	let mut v322: u32;
	let mut v323: u64;
	let mut v324: u32;
	let mut v485: u64;
	let mut v486: i16;
	let mut v331: u32;
	let mut v332: i16;
	let mut v334: u32;
	let mut v337: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v341: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v389: u64;
	let mut v394: u32;
	let mut v396: u32;
	let mut v397: u32;
	let mut v398: u32;
	let mut v399: u64;
	let mut v400: i32;
	let mut v402: f32;
	let mut v403: u64;
	let mut v404: i32;
	let mut v406: f32;
	let mut v407: f32;
	let mut v408: u32;
	let mut v411: u64;
	let mut v417: u64;
	let mut v420: u64;
	let mut v491: u64;
	let mut v492: i32;
	let mut v493: u64;
	let mut v494: i32;
	let mut v346: u64;
	let mut v347: i16;
	let mut v499: u64;
	let mut v500: i32;
	let mut v501: u64;
	let mut v502: i32;
	let mut v352: u64;
	let mut v353: i16;
	let mut v507: u64;
	let mut v508: i32;
	let mut v509: u64;
	let mut v510: i32;
	let mut v358: u64;
	let mut v359: i32;
	let mut v360: u64;
	let mut v361: i32;
	let mut v366: u64;
	let mut v367: i32;
	let mut v368: u64;
	let mut v369: i32;
	let mut v374: u64;
	let mut v375: i32;
	let mut v376: u64;
	let mut v377: i32;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v44 = (((v7 as u64)) as *const u32).read_unaligned();
		v46 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v51 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v55 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v51 >= v55)) {
				return;
			} else {
				v60 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v65 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v60 >= v65)) {
					return;
				} else {
					v69 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v74 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v69 >= v74)) {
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
	v79 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v79 >= v44)) {
		return;
	} else {
		v83 = (fp as u64).wrapping_add(14080);
		v84 = (v79 as u64);
		v86 = v15.wrapping_add(v84.wrapping_mul(32u64));
		core::ptr::copy((v86 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
		v88 = (fp as u64).wrapping_add(14108);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		if ((((v89 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v98 = v15.wrapping_add((((v79.checked_div(v46).unwrap_or(0).wrapping_mul(v46) as u64)).wrapping_mul(32u64)));
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v101 = (((v98.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v103 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v83 as u64)) as *const u32).read_unaligned();
			v105 = v104.wrapping_sub(v99);
			v106 = (fp as u64).wrapping_add(14088);
			v107 = (((v106 as u64)) as *const u32).read_unaligned();
			v108 = v107.wrapping_sub(v101);
			v109 = (fp as u64).wrapping_add(14096);
			v110 = (((v109 as u64)) as *const u32).read_unaligned();
			v111 = v110.wrapping_sub(v103);
			v112 = (fp as u64).wrapping_add(14084);
			v113 = (((v112 as u64)) as *const u32).read_unaligned();
			if ((v113 == 0u32)) {
				v116 = (fp as u64).wrapping_add(17152);
				v118 = v10.wrapping_add(v84.wrapping_mul(12u64));
				core::ptr::copy((v118 as u64) as *const u8, (v116 as u64) as *mut u8, 12);
				v120 = (((v116 as u64)) as *const i32).read_unaligned();
				v122 = (((v120 as f32)) * f32::from_bits(813694976u32));
				v123 = (fp as u64).wrapping_add(17156);
				v124 = (((v123 as u64)) as *const i32).read_unaligned();
				v126 = (((v124 as f32)) * f32::from_bits(813694976u32));
				v127 = (v122 + v126);
				v128 = (((v106 as u64)) as *const u32).read_unaligned();
				v132 = v17.wrapping_add((((v128.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v132 as u64)) as *mut f32).write_unaligned(((v122 / v127)));
				v135 = (((v106 as u64)) as *const u32).read_unaligned();
				v140 = v17.wrapping_add((((v135.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v140 as u64)) as *mut f32).write_unaligned(((v126 / v127)));
				v143 = v86.wrapping_add(24u64);
				(((v143 as u64)) as *mut i32).write_unaligned(((((v108 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v149 = (fp as u64).wrapping_add(17152);
				v151 = v9.wrapping_add(v84.wrapping_mul(28u64));
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 28);
				v156 = v11.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(8u64)));
				v157 = (((v149 as u64)) as *const u32).read_unaligned();
				v158 = v26.wrapping_add(0u64);
				v160 = (((v156.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v158 as u64)) as *mut u32).write_unaligned(v160);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v169, v170, v171, v172, v173) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b27: {
						v174 = v169.wrapping_sub(1u32);
						v175 = (v174 as u64);
						v176 = v175.wrapping_mul(4u64);
						v178 = (((v26.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
						v180 = (((v28.wrapping_add(v175) as u64)) as *const u8).read_unaligned();
						v181 = (v180 as u32);
						v182 = v29.wrapping_add(v175);
						v183 = (((v182 as u64)) as *const u8).read_unaligned();
						v184 = (v183 as u32);
						if ((v184 == 0u32)) {
							'b24: {
								v187 = (fp as u64).wrapping_add(21248);
								v188 = (v178 as u64);
								v190 = v12.wrapping_add(v188.wrapping_mul(40u64));
								core::ptr::copy((v190 as u64) as *const u8, (v187 as u64) as *mut u8, 40);
								v192 = (fp as u64).wrapping_add(21252);
								v193 = (((v192 as u64)) as *const i16).read_unaligned();
								v197 = (((v8.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v199 = (((v197 & 65535u32)) as u16);
								v202 = (((v197.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v205 = (((v197.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v206 = (fp as u64).wrapping_add(21254);
								v207 = (((v206 as u64)) as *const i16).read_unaligned();
								v208 = (v207 as u32);
								if ((((v205 as u32)) == 2u32)) {
									v221 = v111.wrapping_add(v170);
									v222 = (((v109 as u64)) as *const u32).read_unaligned();
									v224 = v222.wrapping_add(v170).wrapping_mul(16u32);
									v225 = (fp as u64).wrapping_add(21284);
									v226 = (((v225 as u64)) as *const u32).read_unaligned();
									v227 = v226.wrapping_mul(16u32);
									v259 = 0u32;
									'l23: loop {
										v263 = v18.wrapping_add((((v224.wrapping_add(v259) as u64)).wrapping_mul(4u64)));
										v268 = (((v13.wrapping_add((((v227.wrapping_add(v259) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										(((v263 as u64)) as *mut u32).write_unaligned(v268);
										v270 = v259.wrapping_add(1u32);
										if ((v270 < 16u32)) {
											v259 = v270;
											continue 'l23;
										} else {
											v274 = v170.wrapping_add(1u32);
											(v230, v231) = (v221, v274);
											break 'b24;
										}
									}
								} else {
									(v230, v231) = (v208, v170);
									break 'b24;
								}
							}
							'b37: {
								v232 = v171.wrapping_add(1u32);
								v233 = (((v83 as u64)) as *const u32).read_unaligned();
								v234 = v233.wrapping_add(v171);
								v237 = (((v105.wrapping_add(v171) as i32)) as u32);
								v238 = (fp as u64).wrapping_add(24576);
								core::ptr::write_bytes((v238 as u64) as *mut u8, 0, 16);
								(((v238 as u64)) as *mut u16).write_unaligned(v199);
								v241 = (fp as u64).wrapping_add(24578);
								(((v241 as u64)) as *mut u8).write_unaligned(v202);
								v243 = (fp as u64).wrapping_add(24579);
								(((v243 as u64)) as *mut u8).write_unaligned(v205);
								v245 = (fp as u64).wrapping_add(24580);
								(((v245 as u64)) as *mut u32).write_unaligned(v230);
								v247 = (fp as u64).wrapping_add(24584);
								(((v247 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v249 = (fp as u64).wrapping_add(24588);
								(((v249 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v253 = v16.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v238 as u64) as *const u8, (v253 as u64) as *mut u8, 16);
								(((v27.wrapping_add(v176) as u64)) as *mut u32).write_unaligned(v234);
								if ((v169 == 1u32)) {
									v276 = (v237 as i32);
									v288 = v276;
									break 'b37;
								} else {
									v279 = (v174.wrapping_sub(1u32) as u64);
									v282 = (((v27.wrapping_add(v279.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									v284 = (((v29.wrapping_add(v279) as u64)) as *const u8).read_unaligned();
									if ((((v284 as u32)) == 1u32)) {
										v300 = v16.wrapping_add((((v282 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										(((v300 as u64)) as *mut i32).write_unaligned(((v237 as i32)));
										v288 = v172;
										break 'b37;
									} else {
										v307 = v16.wrapping_add((((v282 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										(((v307 as u64)) as *mut i32).write_unaligned(((v237 as i32)));
										v288 = v172;
										break 'b37;
									}
								}
							}
							'b50: {
								(((v182 as u64)) as *mut u8).write_unaligned(1u8);
								v290 = (fp as u64).wrapping_add(25344);
								v292 = v14.wrapping_add(v188.wrapping_mul(4u64));
								core::ptr::copy((v292 as u64) as *const u8, (v290 as u64) as *mut u8, 4);
								v294 = v181.wrapping_add(1u32);
								if ((v294 < v157)) {
									v311 = (((v290 as u64)) as *const i16).read_unaligned();
									if ((((v311 as i32)) >= (0i64 as i32))) {
										v316 = (fp as u64).wrapping_add(26112);
										v319 = v156.wrapping_add((((v294 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v319 as u64) as *const u8, (v316 as u64) as *mut u8, 8);
										v321 = (((v290 as u64)) as *const i16).read_unaligned();
										v322 = (v321 as u32);
										v323 = (fp as u64).wrapping_add(26116);
										v324 = (((v323 as u64)) as *const u32).read_unaligned();
										if ((v322 < v324)) {
											v331 = (((v316 as u64)) as *const u32).read_unaligned();
											v332 = (((v290 as u64)) as *const i16).read_unaligned();
											v334 = v331.wrapping_add(((v332 as u32)));
											v337 = v12.wrapping_add((((v334 as u64)).wrapping_mul(40u64)));
											v338 = (fp as u64).wrapping_add(28160);
											core::ptr::copy((v337 as u64) as *const u8, (v338 as u64) as *mut u8, 40);
											v340 = (fp as u64).wrapping_add(28192);
											v341 = (((v340 as u64)) as *const u32).read_unaligned();
											if ((v341 == 0u32)) {
												(v328, v329) = (false, v334);
												break 'b50;
											} else {
												v346 = (fp as u64).wrapping_add(28164);
												v347 = (((v346 as u64)) as *const i16).read_unaligned();
												if ((((v347 as i32)) < (0i64 as i32))) {
													(v328, v329) = (false, v334);
													break 'b50;
												} else {
													v352 = (fp as u64).wrapping_add(28166);
													v353 = (((v352 as u64)) as *const i16).read_unaligned();
													if ((((v353 as i32)) < (0i64 as i32))) {
														(v328, v329) = (false, v334);
														break 'b50;
													} else {
														v358 = (fp as u64).wrapping_add(28176);
														v359 = (((v358 as u64)) as *const i32).read_unaligned();
														v360 = (fp as u64).wrapping_add(28188);
														v361 = (((v360 as u64)) as *const i32).read_unaligned();
														if ((v359.wrapping_add(v361) == (0i64 as i32))) {
															(v328, v329) = (false, v334);
															break 'b50;
														} else {
															v366 = (fp as u64).wrapping_add(28168);
															v367 = (((v366 as u64)) as *const i32).read_unaligned();
															v368 = (fp as u64).wrapping_add(28180);
															v369 = (((v368 as u64)) as *const i32).read_unaligned();
															if ((v367.wrapping_add(v369) == (0i64 as i32))) {
																(v328, v329) = (false, v334);
																break 'b50;
															} else {
																v374 = (fp as u64).wrapping_add(28172);
																v375 = (((v374 as u64)) as *const i32).read_unaligned();
																v376 = (fp as u64).wrapping_add(28184);
																v377 = (((v376 as u64)) as *const i32).read_unaligned();
																if ((v375.wrapping_add(v377) == (0i64 as i32))) {
																	(v328, v329) = (false, v334);
																	break 'b50;
																} else {
																	(v328, v329) = (true, v334);
																	break 'b50;
																}
															}
														}
													}
												}
											}
										} else {
											(v328, v329) = (false, 0u32);
											break 'b50;
										}
									} else {
										(v328, v329) = (false, 0u32);
										break 'b50;
									}
								} else {
									(v328, v329) = (false, 0u32);
									break 'b50;
								}
							}
							if v328 {
								v383 = (v169 as u64);
								v384 = v383.wrapping_mul(4u64);
								(((v26.wrapping_add(v384) as u64)) as *mut u32).write_unaligned(v329);
								(((v27.wrapping_add(v384) as u64)) as *mut u32).write_unaligned(0u32);
								v389 = v28.wrapping_add(v383);
								(((v389 as u64)) as *mut u8).write_unaligned(((v294 as u8)));
								(((v29.wrapping_add(v383) as u64)) as *mut u8).write_unaligned(0u8);
								v394 = v169.wrapping_add(1u32);
								(v214, v215, v216, v217, v218) = (v394, v231, v232, v288, v173);
								break 'b27;
							} else {
								v396 = v173.wrapping_add(1u32);
								v397 = (((v106 as u64)) as *const u32).read_unaligned();
								v398 = v397.wrapping_add(v173);
								v399 = (fp as u64).wrapping_add(21256);
								v400 = (((v399 as u64)) as *const i32).read_unaligned();
								v402 = (((v400 as f32)) * f32::from_bits(813694976u32));
								v403 = (fp as u64).wrapping_add(21260);
								v404 = (((v403 as u64)) as *const i32).read_unaligned();
								v406 = (((v404 as f32)) * f32::from_bits(813694976u32));
								v407 = (v402 + v406);
								v408 = v398.wrapping_mul(2u32);
								v411 = v17.wrapping_add((((v408 as u64)).wrapping_mul(4u64)));
								(((v411 as u64)) as *mut f32).write_unaligned(((v402 / v407)));
								v417 = v17.wrapping_add((((v408.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v417 as u64)) as *mut f32).write_unaligned(((v406 / v407)));
								v420 = v253.wrapping_add(8u64);
								(((v420 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v214, v215, v216, v217, v218) = (v169, v231, v232, v288, v396);
								break 'b27;
							}
						} else {
							if ((v184 == 1u32)) {
								'b34: {
									v427 = (fp as u64).wrapping_add(21248);
									v428 = (v178 as u64);
									v430 = v12.wrapping_add(v428.wrapping_mul(40u64));
									core::ptr::copy((v430 as u64) as *const u8, (v427 as u64) as *mut u8, 40);
									v433 = (((v27.wrapping_add(v176) as u64)) as *const u32).read_unaligned();
									(((v182 as u64)) as *mut u8).write_unaligned(2u8);
									v435 = (fp as u64).wrapping_add(24576);
									v437 = v14.wrapping_add(v428.wrapping_mul(4u64));
									core::ptr::copy((v437 as u64) as *const u8, (v435 as u64) as *mut u8, 4);
									v439 = v181.wrapping_add(1u32);
									if ((v439 < v157)) {
										v443 = (fp as u64).wrapping_add(24578);
										v444 = (((v443 as u64)) as *const i16).read_unaligned();
										if ((((v444 as i32)) >= (0i64 as i32))) {
											v449 = (fp as u64).wrapping_add(25344);
											v452 = v156.wrapping_add((((v439 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v452 as u64) as *const u8, (v449 as u64) as *mut u8, 8);
											v454 = (((v443 as u64)) as *const i16).read_unaligned();
											v455 = (v454 as u32);
											v456 = (fp as u64).wrapping_add(25348);
											v457 = (((v456 as u64)) as *const u32).read_unaligned();
											if ((v455 < v457)) {
												v464 = (((v449 as u64)) as *const u32).read_unaligned();
												v465 = (((v443 as u64)) as *const i16).read_unaligned();
												v467 = v464.wrapping_add(((v465 as u32)));
												v470 = v12.wrapping_add((((v467 as u64)).wrapping_mul(40u64)));
												v471 = (fp as u64).wrapping_add(28160);
												core::ptr::copy((v470 as u64) as *const u8, (v471 as u64) as *mut u8, 40);
												v473 = (fp as u64).wrapping_add(28192);
												v474 = (((v473 as u64)) as *const u32).read_unaligned();
												if ((v474 == 0u32)) {
													(v461, v462) = (false, v467);
													break 'b34;
												} else {
													v479 = (fp as u64).wrapping_add(28164);
													v480 = (((v479 as u64)) as *const i16).read_unaligned();
													if ((((v480 as i32)) < (0i64 as i32))) {
														(v461, v462) = (false, v467);
														break 'b34;
													} else {
														v485 = (fp as u64).wrapping_add(28166);
														v486 = (((v485 as u64)) as *const i16).read_unaligned();
														if ((((v486 as i32)) < (0i64 as i32))) {
															(v461, v462) = (false, v467);
															break 'b34;
														} else {
															v491 = (fp as u64).wrapping_add(28176);
															v492 = (((v491 as u64)) as *const i32).read_unaligned();
															v493 = (fp as u64).wrapping_add(28188);
															v494 = (((v493 as u64)) as *const i32).read_unaligned();
															if ((v492.wrapping_add(v494) == (0i64 as i32))) {
																(v461, v462) = (false, v467);
																break 'b34;
															} else {
																v499 = (fp as u64).wrapping_add(28168);
																v500 = (((v499 as u64)) as *const i32).read_unaligned();
																v501 = (fp as u64).wrapping_add(28180);
																v502 = (((v501 as u64)) as *const i32).read_unaligned();
																if ((v500.wrapping_add(v502) == (0i64 as i32))) {
																	(v461, v462) = (false, v467);
																	break 'b34;
																} else {
																	v507 = (fp as u64).wrapping_add(28172);
																	v508 = (((v507 as u64)) as *const i32).read_unaligned();
																	v509 = (fp as u64).wrapping_add(28184);
																	v510 = (((v509 as u64)) as *const i32).read_unaligned();
																	if ((v508.wrapping_add(v510) == (0i64 as i32))) {
																		(v461, v462) = (false, v467);
																		break 'b34;
																	} else {
																		(v461, v462) = (true, v467);
																		break 'b34;
																	}
																}
															}
														}
													}
												}
											} else {
												(v461, v462) = (false, 0u32);
												break 'b34;
											}
										} else {
											(v461, v462) = (false, 0u32);
											break 'b34;
										}
									} else {
										(v461, v462) = (false, 0u32);
										break 'b34;
									}
								}
								if v461 {
									v516 = (v169 as u64);
									v517 = v516.wrapping_mul(4u64);
									(((v26.wrapping_add(v517) as u64)) as *mut u32).write_unaligned(v462);
									(((v27.wrapping_add(v517) as u64)) as *mut u32).write_unaligned(0u32);
									v522 = v28.wrapping_add(v516);
									(((v522 as u64)) as *mut u8).write_unaligned(((v439 as u8)));
									(((v29.wrapping_add(v516) as u64)) as *mut u8).write_unaligned(0u8);
									v527 = v169.wrapping_add(1u32);
									(v214, v215, v216, v217, v218) = (v527, v170, v171, v172, v173);
									break 'b27;
								} else {
									v529 = v173.wrapping_add(1u32);
									v530 = (((v106 as u64)) as *const u32).read_unaligned();
									v531 = v530.wrapping_add(v173);
									v532 = (fp as u64).wrapping_add(21268);
									v533 = (((v532 as u64)) as *const i32).read_unaligned();
									v535 = (((v533 as f32)) * f32::from_bits(813694976u32));
									v536 = (fp as u64).wrapping_add(21272);
									v537 = (((v536 as u64)) as *const i32).read_unaligned();
									v539 = (((v537 as f32)) * f32::from_bits(813694976u32));
									v540 = (v535 + v539);
									v541 = v531.wrapping_mul(2u32);
									v544 = v17.wrapping_add((((v541 as u64)).wrapping_mul(4u64)));
									(((v544 as u64)) as *mut f32).write_unaligned(((v535 / v540)));
									v550 = v17.wrapping_add((((v541.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									(((v550 as u64)) as *mut f32).write_unaligned(((v539 / v540)));
									v556 = v16.wrapping_add((((v433 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v556 as u64)) as *mut i32).write_unaligned(((((v108.wrapping_add(v173) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v214, v215, v216, v217, v218) = (v169, v170, v171, v172, v529);
									break 'b27;
								}
							} else {
								(v214, v215, v216, v217, v218) = (v174, v170, v171, v172, v173);
								break 'b27;
							}
						}
					}
					if ((v214 > 0u32)) {
						(v169, v170, v171, v172, v173) = (v214, v215, v216, v217, v218);
						continue 'l16;
					} else {
						(((v86.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v217);
						return;
					}
				}
			}
		}
	}
}

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i73bb1f064b91ec6f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a5: R<1>) -> R<1> {
	let a1: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v25: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: i64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v110: u32;
	let mut v113: R<1>;
	let mut v114: u32;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v123: bool;
	let mut v119: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: u32;
	'b3: {
		v10 = k;
		v25 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v25 == 2u32)) {
			v29 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = add_r(splat(v29 as u32), a5);
			v34 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v30.0[r], v10.0[r])));
			v36 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v38 = clt_r(v34, splat(v36 as u32));
			v39 = bic_r(v10, v38);
			v41 = (((base_on(&v39, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
			v42 = bsl_r(v39, splat(v41 as u32), v34);
			v46 = v42;
			break 'b3;
		} else {
			if ((v25 == 1u32)) {
				v49 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v50 = add_r(splat(v49 as u32), a5);
				v54 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v50.0[r], v10.0[r])));
				v56 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v57 = a0.wrapping_add(12u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v60 = clt_r(v54, splat(v58 as u32));
				v61 = bic_r(v10, v60);
				v62 = (((base_on(&v61, (v57 as u64)) as u64)) as *const u32).read_unaligned();
				v64 = add_r(splat(v56 as u32), bsl_r(v61, splat(v62 as u32), v54));
				v68 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v64.0[r], v10.0[r])));
				v46 = v68;
				break 'b3;
			} else {
				v71 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v72 = add_r(splat(v71 as u32), a5);
				v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 8);
				v79 = lt64(splat64(9218868437227405312u64 as u64), and_r(v76, splat64(9223372036854775807u64 as u64)));
				v80 = and_r(v10, v79);
				v81 = (9223372036854775808u64 as i64);
				v82 = bic_r(v10, v80);
				v84 = eq64(v76, splat64(9223372036854775808u64 as u64));
				v85 = and_r(v82, v84);
				v87 = bsl_w(v85, splat64(0u64 as u64), v76);
				v89 = lt64s(v87, splat64((0i64 as i64) as u64));
				v90 = bic_r(v82, v89);
				v93 = bsl_w(v82, bsl_w(v90, v87, eor_r(v87, splat64((9223372036854775807i64 as i64) as u64))), splat64(v81 as u64));
				v95 = eq64(v93, splat64(v81 as u64));
				v96 = and_r(v10, v95);
				v97 = bic_r(v10, v95);
				v99 = (((base_on(&v96, (a0.wrapping_add(24u64) as u64)) as u64)) as *const u32).read_unaligned();
				v100 = any(&v97);
				if v100 {
					v103 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v106 = a3.wrapping_add((((v103 as u64)).wrapping_mul(8u64)));
					v108 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v110 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					(v113, v114, v115, v116) = (v97, 0u32, splat(0u32 as u32), splat(v108 as u32));
					'l8: loop {
						'b13: {
							v117 = any(&v113);
							if v117 {
								'b14: {
									v123 = (v114 < 32u32);
									if v123 {
										v127 = bsl_r(v113, clt_r(v115, v116), splat(if v123 { u32::MAX } else { 0 }));
										v130 = v127;
										break 'b14;
									} else {
										v130 = splat(if v123 { u32::MAX } else { 0 });
										break 'b14;
									}
								}
								v131 = v130;
								v132 = and_r(v113, v131);
								v133 = any(&v132);
								if v133 {
									v136 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v115, v116).0[r], vdupq_n_s32(-1))));
									v140 = ld_u64((0u64.wrapping_add((v106 as u64))) as *const u8, ix_on(v132, v136), 8);
									v142 = lt64s(v140, v93);
									v143 = and_r(v132, v142);
									v144 = bic_r(v132, v142);
									v146 = bsl_r(v143, add_r(v136, splat(1u32 as u32)), v115);
									v147 = bsl_r(v144, v136, v116);
									if v133 {
										v150 = v114.wrapping_add(1u32);
										(v113, v114, v115, v116) = (v132, v150, v146, v147);
										continue 'l8;
									} else {
										v119 = v146;
										break 'b13;
									}
								} else {
									v119 = v115;
									break 'b13;
								}
							} else {
								v119 = v115;
								break 'b13;
							}
						}
						v121 = bsl_r(v97, add_r(splat(v110 as u32), v119), splat(v99 as u32));
						v46 = v121;
						break 'b3;
					}
				} else {
					v46 = splat(v99 as u32);
					break 'b3;
				}
			}
		}
	}
	return v46;
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74264c262f59a108(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u32).read_unaligned();
		v18 = (((v2 as u64)) as *const u32).read_unaligned();
		v20 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v22 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0)) {
			v29 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v33 = (((v8.wrapping_add((((v9 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v29 >= v33)) {
				return 4294967295;
			} else {
				v38 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v43 = (((v8.wrapping_add((((v9.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v38 >= v43)) {
					return 4294967295;
				} else {
					v47 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v52 = (((v8.wrapping_add((((v9.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 >= v52)) {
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
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v58 = iota(cx.lid0);
	v59 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if ((v57 >= v18)) {
		return 4294967295;
	} else {
		v67 = v3.wrapping_add((((v57.wrapping_mul(v20.wrapping_add(1u32)) as u64)).wrapping_mul(4u64)));
		v71 = v4.wrapping_add((((v57.wrapping_mul(v22) as u64)).wrapping_mul(4u64)));
		v72 = v57.wrapping_mul(v26);
		v76 = v5.wrapping_add((((v72.wrapping_mul(v24) as u64)).wrapping_mul(12u64)));
		v79 = v6.wrapping_add((((v72 as u64)).wrapping_mul(12u64)));
		v81 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v85 = (((v67.wrapping_add((((v81 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v86 = add_r(splat(v85 as u32), v58);
		(v88, v89, v90, v91, v92) = (v1, v86, splat((0i64 as i32) as u32), splat((0i64 as i32) as u32), splat((0i64 as i32) as u32));
		'l12: loop {
			'b17: {
				v93 = any(&v88);
				if v93 {
					v107 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v109 = clt_r(v89, splat(v107 as u32));
					v110 = and_r(v88, v109);
					v111 = any(&v110);
					if v111 {
						v116 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v118 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v110, v89), 12);
						v120 = bsl_r(v110, add_r(v90, v118), v90);
						v122 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v110, v89), 12);
						v124 = bsl_r(v110, add_r(v91, v122), v91);
						v126 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v110, v89), 12);
						v128 = bsl_r(v110, add_r(v92, v126), v92);
						if v111 {
							v131 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v110, v131, v120, v124, v128);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v120, v124, v128);
							break 'b17;
						}
					} else {
						(v95, v96, v97) = (v90, v91, v92);
						break 'b17;
					}
				} else {
					(v95, v96, v97) = (v90, v91, v92);
					break 'b17;
				}
			}
			'b22: {
				v99 = cne_r(v95, splat((0i64 as i32) as u32));
				v100 = and_r(v1, v99);
				v101 = any(&v100);
				if v101 {
					{ let a = [(v79.wrapping_add(0u64) as u64); 16]; let xs = words1(v95); let ys = [0; 16]; let b = bits(&v100); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v139 = cne_r(v96, splat((0i64 as i32) as u32));
				v140 = and_r(v1, v139);
				v141 = any(&v140);
				if v141 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 16]; let xs = words1(v96); let ys = [0; 16]; let b = bits(&v140); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v148 = cne_r(v97, splat((0i64 as i32) as u32));
				v149 = and_r(v1, v148);
				v150 = any(&v149);
				if v150 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 16]; let xs = words1(v97); let ys = [0; 16]; let b = bits(&v149); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(16) as *mut R<1>).write_unaligned(v1);
			(st.add(80) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `predictForest1LaneKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d1fc533798de07d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v14: R<1>;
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
	let mut v32: R<1>;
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
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v88: u32;
	let mut v93: u32;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v128: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v166: u64;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v460: R<1>;
	let mut v464: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v480: bool;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v440: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v710: u32;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v495: u32;
	let mut v496: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v194: u64;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v497: bool;
	let mut v713: u32;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v512: bool;
	let mut v499: R<1>;
	let mut v717: u16;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: u32;
	let mut v721: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v753: R<1>;
	let mut v758: R<1>;
	let mut v208: u64;
	let mut v210: u32;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v516: R<1>;
	let mut v519: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: f32;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v745: u32;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v687: R<2>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v222: u64;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v525: R<1>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v530: u64;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v543: R<1>;
	let mut v547: R<1>;
	let mut v552: R<1>;
	let mut v557: R<1>;
	let mut v562: R<1>;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v707: R<1>;
	let mut v236: u64;
	let mut v238: u32;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v587: R<1>;
	let mut v591: R<1>;
	let mut v596: R<1>;
	let mut v601: R<1>;
	let mut v606: R<1>;
	let mut v611: R<1>;
	let mut v616: R<1>;
	let mut v621: R<1>;
	let mut v626: R<1>;
	let mut v630: R<1>;
	let mut v635: R<2>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v645: R<2>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v655: R<1>;
	let mut v661: R<1>;
	let mut v664: R<1>;
	let mut v250: u64;
	let mut v252: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v676: u32;
	let mut v264: u64;
	let mut v266: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v307: u64;
	let mut v309: u32;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v321: u64;
	let mut v323: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v363: u64;
	let mut v365: u32;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v377: u64;
	let mut v379: u32;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v385: R<1>;
	let mut v391: u64;
	let mut v393: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v411: R<1>;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v32 = R([vdupq_n_u32(0); 1]);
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
		v106 = { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v107 = { let w0 = words1(v105); let w1 = words1(splat(v104 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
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
	v117 = bic_r(v14, v116);
	v118 = any(&v117);
	if v118 {
		'b19: {
			v120 = v57.checked_div(v59).unwrap_or(0);
			v121 = bsl_r(v117, { let w0 = words1(v109); let w1 = words1(splat(v120 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v123 = sub_r(v109, mul_r(v121, splat(v120 as u32)));
			v125 = add_r(mul_r(v123, splat(v59 as u32)), v121);
			v126 = clt_r(v109, splat(v57 as u32));
			v127 = (v61 <= 8u32);
			v128 = (v61 <= 16u32);
			if v128 {
				'b22: {
					v133 = and_r(v126, ceq_r(v107, splat(0u32 as u32)));
					v134 = and_r(v117, v133);
					v135 = any(&v134);
					if v135 {
						'b25: {
							if ((0u32 < v61)) {
								v166 = v16.wrapping_add((((0u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v168 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v170 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v166, ((v168 as u16)), v123);
								v171 = v170;
								v174 = v171;
								break 'b25;
							} else {
								v174 = splat(0u32 as u32);
								break 'b25;
							}
						}
						'b38: {
							if ((1u32 < v61)) {
								v180 = v16.wrapping_add((((1u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v182 = (((v17.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v184 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v180, ((v182 as u16)), v123);
								v185 = v184;
								v188 = v185;
								break 'b38;
							} else {
								v188 = splat(0u32 as u32);
								break 'b38;
							}
						}
						'b49: {
							if ((2u32 < v61)) {
								v194 = v16.wrapping_add((((2u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v196 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v198 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v194, ((v196 as u16)), v123);
								v199 = v198;
								v202 = v199;
								break 'b49;
							} else {
								v202 = splat(0u32 as u32);
								break 'b49;
							}
						}
						'b62: {
							if ((3u32 < v61)) {
								v208 = v16.wrapping_add((((3u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v210 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v212 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v208, ((v210 as u16)), v123);
								v213 = v212;
								v216 = v213;
								break 'b62;
							} else {
								v216 = splat(0u32 as u32);
								break 'b62;
							}
						}
						'b75: {
							if ((4u32 < v61)) {
								v222 = v16.wrapping_add((((4u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v224 = (((v17.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v226 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v222, ((v224 as u16)), v123);
								v227 = v226;
								v230 = v227;
								break 'b75;
							} else {
								v230 = splat(0u32 as u32);
								break 'b75;
							}
						}
						'b85: {
							if ((5u32 < v61)) {
								v236 = v16.wrapping_add((((5u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v238 = (((v17.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v240 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v236, ((v238 as u16)), v123);
								v241 = v240;
								v244 = v241;
								break 'b85;
							} else {
								v244 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b91: {
							if ((6u32 < v61)) {
								v250 = v16.wrapping_add((((6u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v252 = (((v17.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v254 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v250, ((v252 as u16)), v123);
								v255 = v254;
								v258 = v255;
								break 'b91;
							} else {
								v258 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b96: {
							if ((7u32 < v61)) {
								v264 = v16.wrapping_add((((7u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
								v266 = (((v17.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v268 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v264, ((v266 as u16)), v123);
								v269 = v268;
								v272 = v269;
								break 'b96;
							} else {
								v272 = splat(0u32 as u32);
								break 'b96;
							}
						}
						v275 = bsl_r(v134, orr_r(v174, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v188.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v278 = bsl_r(v134, orr_r(v202, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v216.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v281 = bsl_r(v134, orr_r(v230, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v244.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						v284 = bsl_r(v134, orr_r(v258, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v272.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
						if ((!v127)) {
							'b101: {
								if ((8u32 < v61)) {
									v293 = v16.wrapping_add((((8u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v295 = (((v17.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v297 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v293, ((v295 as u16)), v123);
									v298 = v297;
									v301 = v298;
									break 'b101;
								} else {
									v301 = splat(0u32 as u32);
									break 'b101;
								}
							}
							'b104: {
								if ((9u32 < v61)) {
									v307 = v16.wrapping_add((((9u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v309 = (((v17.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v311 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v307, ((v309 as u16)), v123);
									v312 = v311;
									v315 = v312;
									break 'b104;
								} else {
									v315 = splat(0u32 as u32);
									break 'b104;
								}
							}
							'b107: {
								if ((10u32 < v61)) {
									v321 = v16.wrapping_add((((10u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v323 = (((v17.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v325 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v321, ((v323 as u16)), v123);
									v326 = v325;
									v329 = v326;
									break 'b107;
								} else {
									v329 = splat(0u32 as u32);
									break 'b107;
								}
							}
							'b110: {
								if ((11u32 < v61)) {
									v335 = v16.wrapping_add((((11u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v337 = (((v17.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v339 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v335, ((v337 as u16)), v123);
									v340 = v339;
									v343 = v340;
									break 'b110;
								} else {
									v343 = splat(0u32 as u32);
									break 'b110;
								}
							}
							'b113: {
								if ((12u32 < v61)) {
									v349 = v16.wrapping_add((((12u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v351 = (((v17.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v353 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v349, ((v351 as u16)), v123);
									v354 = v353;
									v357 = v354;
									break 'b113;
								} else {
									v357 = splat(0u32 as u32);
									break 'b113;
								}
							}
							'b116: {
								if ((13u32 < v61)) {
									v363 = v16.wrapping_add((((13u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v365 = (((v17.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v367 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v363, ((v365 as u16)), v123);
									v368 = v367;
									v371 = v368;
									break 'b116;
								} else {
									v371 = splat(0u32 as u32);
									break 'b116;
								}
							}
							'b119: {
								if ((14u32 < v61)) {
									v377 = v16.wrapping_add((((14u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v379 = (((v17.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
									v381 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v377, ((v379 as u16)), v123);
									v382 = v381;
									v385 = v382;
									break 'b119;
								} else {
									v385 = splat(0u32 as u32);
									break 'b119;
								}
							}
							'b122: {
								if ((15u32 < v61)) {
									v391 = v16.wrapping_add((((15u32.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
									v393 = (((v17.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
									v395 = i0a688b5862f988e2(cx, fp.wrapping_add(27648), v134, v391, ((v393 as u16)), v123);
									v396 = v395;
									v399 = v396;
									break 'b122;
								} else {
									v399 = splat(0u32 as u32);
									break 'b122;
								}
							}
							v402 = bsl_r(v134, orr_r(v301, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v315.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v405 = bsl_r(v134, orr_r(v329, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v343.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v408 = bsl_r(v134, orr_r(v357, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v371.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							v411 = bsl_r(v134, orr_r(v385, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v399.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
							(v153, v154, v155, v156, v157, v158, v159, v160) = (v275, v278, v281, v284, v402, v405, v408, v411);
							break 'b22;
						} else {
							(v153, v154, v155, v156, v157, v158, v159, v160) = (v275, v278, v281, v284, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b22;
						}
					} else {
						(v153, v154, v155, v156, v157, v158, v159, v160) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b22;
					}
				}
				if ((v65 > 1u32)) {
					v413 = v153;
					v414 = and_r(v106, splat(0xffff));
					v415 = v413;
					v416 = v414;
					v417 = { let v = words1(v415); let l = words1(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v419 = v417;
					v422 = { let v = words1(v154); let l = words1(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v424 = v422;
					v427 = { let v = words1(v155); let l = words1(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v429 = v427;
					v432 = { let v = words1(v156); let l = words1(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
					v434 = v432;
					if ((!v127)) {
						v440 = { let v = words1(v157); let l = words1(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v442 = v440;
						v445 = { let v = words1(v158); let l = words1(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v447 = v445;
						v450 = { let v = words1(v159); let l = words1(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v452 = v450;
						v455 = { let v = words1(v160); let l = words1(v416); let b = bits(&v117); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v457 = v455;
						(v138, v139, v140, v141, v142, v143, v144, v145) = (v419, v424, v429, v434, v442, v447, v452, v457);
						break 'b19;
					} else {
						(v138, v139, v140, v141, v142, v143, v144, v145) = (v419, v424, v429, v434, v157, v158, v159, v160);
						break 'b19;
					}
				} else {
					(v138, v139, v140, v141, v142, v143, v144, v145) = (v153, v154, v155, v156, v157, v158, v159, v160);
					break 'b19;
				}
			} else {
				(v138, v139, v140, v141, v142, v143, v144, v145) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b19;
			}
		}
		'b29: {
			v146 = v126;
			v147 = and_r(v117, v146);
			v148 = any(&v147);
			if v148 {
				v460 = add_r(v121, splat(1u32 as u32));
				v464 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v460.0[r], v147.0[r])));
				v468 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v121.0[r], v147.0[r])));
				v469 = add_r(v468, v107);
				(v475, v476, v477, v478, v479) = (v147, v469, v32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l28: loop {
					v480 = any(&v475);
					if v480 {
						v483 = clt_r(v476, v464);
						v484 = and_r(v475, v483);
						v485 = any(&v484);
						if v485 {
							v489 = mul64(cat_w(v476, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v491 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v476.0[r], v484.0[r])));
							(v494, v495, v496) = (v484, 0u32, v491);
							'l45: loop {
								'b59: {
									v497 = any(&v494);
									if v497 {
										'b63: {
											v512 = (v495 < v63);
											if v512 {
												v516 = bsl_r(v494, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v496.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v512 { u32::MAX } else { 0 }));
												v519 = v516;
												break 'b63;
											} else {
												v519 = splat(if v512 { u32::MAX } else { 0 });
												break 'b63;
											}
										}
										v520 = v519;
										v521 = and_r(v494, v520);
										v522 = any(&v521);
										if v522 {
											'b82: {
												v525 = mul_r(v496, splat(2u32 as u32));
												v527 = mul64(cat_w(v525, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
												v529 = ld_u64((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v521, v525), 8);
												v530 = v18.wrapping_add(8u64);
												v532 = ld_u64((0u64.wrapping_add((v530 as u64))) as *const u8, ix_on(v521, v525), 8);
												v533 = lo::<1, 2>(v529);
												v535 = lo::<1, 2>(shr64(v529, (32u64 as u32) % 64));
												v536 = lo::<1, 2>(v532);
												v538 = lo::<1, 2>(shr64(v532, (32u64 as u32) % 64));
												v539 = and_r(v533, splat(65535u32 as u32));
												v540 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v533.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v127 {
													v543 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v539.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v547 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v543, splat(0u32 as u32)), splat(1))), v138);
													v552 = orr_r(v547, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v543, splat(1u32 as u32)), splat(1))), v139));
													v557 = orr_r(v552, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v543, splat(2u32 as u32)), splat(1))), v140));
													v562 = orr_r(v557, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v543, splat(3u32 as u32)), splat(1))), v141));
													v566 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v562.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v539, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v569 = v566;
													break 'b82;
												} else {
													if v128 {
														v587 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v539.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
														v591 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v587, splat(0u32 as u32)), splat(1))), v138);
														v596 = orr_r(v591, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v587, splat(1u32 as u32)), splat(1))), v139));
														v601 = orr_r(v596, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v587, splat(2u32 as u32)), splat(1))), v140));
														v606 = orr_r(v601, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v587, splat(3u32 as u32)), splat(1))), v141));
														v611 = orr_r(v606, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v587, splat(4u32 as u32)), splat(1))), v142));
														v616 = orr_r(v611, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v587, splat(5u32 as u32)), splat(1))), v143));
														v621 = orr_r(v616, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v587, splat(6u32 as u32)), splat(1))), v144));
														v626 = orr_r(v621, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v587, splat(7u32 as u32)), splat(1))), v145));
														v630 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v626.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v539, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
														v569 = v630;
														break 'b82;
													} else {
														v635 = add64(splat64(v16 as u64), mul64(cat_w(mul_r(v539, splat(v67 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v639 = iffe0b0e71ee6c51d(cx, fp.wrapping_add(27648), v521, v635, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v533.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v123);
														v640 = v639;
														v569 = v640;
														break 'b82;
													}
												}
											}
											'b90: {
												v570 = ceq_r(v540, splat(1u32 as u32));
												v571 = clt_r(v569, v535);
												v572 = and_r(v570, splat(1));
												v574 = and_r(v572, and_r(v571, splat(1)));
												v575 = ceq_r(v540, splat(0u32 as u32));
												v576 = ceq_r(v569, v535);
												v577 = and_r(v575, splat(1));
												v581 = cne_r(orr_r(v574, and_r(v577, and_r(v576, splat(1)))), R([vdupq_n_u32(0); 1]));
												v583 = ceq_r(v540, splat(2u32 as u32));
												v584 = and_r(v521, v583);
												v585 = any(&v584);
												if v585 {
													v645 = add64(splat64(v19 as u64), mul64(cat_w(mul_r(v535, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v647 = and_r(v569, splat(0xffff));
													v648 = clt_r(v647, splat(512u32 as u32));
													v649 = v648;
													v650 = and_r(v584, v649);
													v655 = lda_u32(add64(v645, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v647.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v650);
													v661 = bsl_r(v584, and_r(v648, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v655.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v647, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v581);
													v664 = v661;
													break 'b90;
												} else {
													v664 = v581;
													break 'b90;
												}
											}
											v666 = sub_r(R([vdupq_n_u32(0); 1]), and_r(v664, splat(1)));
											v667 = and_r(v666, v536);
											v672 = bsl_r(v521, orr_r(v667, and_r(mvn_r(v666), v538)), v496);
											v673 = bic_r(v521, v116);
											v674 = any(&v673);
											if v674 {
												v676 = v495.wrapping_add(1u32);
												(v494, v495, v496) = (v673, v676, v672);
												continue 'l45;
											} else {
												v499 = v672;
												break 'b59;
											}
										} else {
											v499 = v496;
											break 'b59;
										}
									} else {
										v499 = v496;
										break 'b59;
									}
								}
								'b72: {
									v500 = bic_r(v484, v116);
									v502 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v499.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v503 = and_r(v500, v502);
									v504 = f32::from_bits(2143289344u32 as u32);
									v505 = bsl_r(v503, splat(v504.to_bits()), v478);
									v506 = bsl_r(v503, splat(v504.to_bits()), v479);
									v507 = orr_r(v477, v503);
									v508 = bic_r(v500, v507);
									v509 = bic_r(v508, v116);
									v510 = any(&v509);
									if v510 {
										v681 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v499, splat((1i64 as i32) as u32)));
										v683 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v476.0[r], v509.0[r])));
										v687 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v509, v681), 8);
										v690 = ((lo::<1, 2>(v687)));
										v691 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v683.0[r], v690.0[r], v506.0[r])));
										v692 = bsl_r(v509, v691, v506);
										v696 = ((lo::<1, 2>(shr64(v687, (32u64 as u32) % 64))));
										v697 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v683.0[r], v696.0[r], v505.0[r])));
										v698 = bsl_r(v509, v697, v505);
										(v701, v702) = (v698, v692);
										break 'b72;
									} else {
										(v701, v702) = (v505, v506);
										break 'b72;
									}
								}
								v703 = bic_r(v484, v507);
								v704 = bic_r(v703, v116);
								v705 = any(&v704);
								if v705 {
									v707 = add_r(v476, splat(v65 as u32));
									(v475, v476, v477, v478, v479) = (v704, v707, v507, v701, v702);
									continue 'l28;
								} else {
									(v472, v473) = (v702, v701);
									break 'b29;
								}
							}
						} else {
							(v472, v473) = (v479, v478);
							break 'b29;
						}
					} else {
						(v472, v473) = (v479, v478);
						break 'b29;
					}
				}
			} else {
				(v472, v473) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b29;
			}
		}
		if v118 {
			'b48: {
				v710 = v65.wrapping_shr(1u32 as u32);
				if v118 {
					if ((v710 > 0u32)) {
						(v713, v714, v715) = (v710, v472, v473);
						'l52: loop {
							v717 = (v713.wrapping_mul(v104) as u16);
							v718 = v714;
							v719 = v718;
							v720 = (v717 as u32);
							v721 = { let v = words1(v719); let l = words1(splat(v720 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v723 = v721;
							v724 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v714.0[r], v723.0[r])));
							v725 = v715;
							v727 = { let v = words1(v725); let l = words1(splat(v720 as u32)); let b = bits(&v117); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v729 = v727;
							v730 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v715.0[r], v729.0[r])));
							if v118 {
								v745 = v713.wrapping_shr(1u32 as u32);
								if v118 {
									if ((v745 > 0u32)) {
										(v713, v714, v715) = (v745, v724, v730);
										continue 'l52;
									} else {
										(v732, v733) = (v724, v730);
										break 'b48;
									}
								} else {
									(v732, v733) = (v724, v730);
									break 'b48;
								}
							} else {
								(v732, v733) = (v724, v730);
								break 'b48;
							}
						}
					} else {
						(v732, v733) = (v472, v473);
						break 'b48;
					}
				} else {
					(v732, v733) = (v472, v473);
					break 'b48;
				}
			}
			v736 = and_r(v126, ceq_r(v107, splat(0u32 as u32)));
			v737 = and_r(v117, v736);
			v738 = any(&v737);
			if v738 {
				v753 = mul_r(splat(2u32 as u32), v125);
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v732, v753, v737); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v758 = add_r(v753, splat(1u32 as u32));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v733, v758, v737); for r in 0..1 { scatter_u32((0u64.wrapping_add((v24 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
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

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e828adaa78b0b0d(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i01ab863b669b371c(cx, k, st),
		1 => ia0ed7936ba552bca(cx, k, st),
		_ => 4294967295,
	}
}

