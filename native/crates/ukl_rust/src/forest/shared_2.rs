//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
pub(super) unsafe fn i1c6768d5ff3160f7(cx: Cx, k: R<2>) {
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
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v355: R<2>;
	let mut v359: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v375: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v594: u32;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v384: R<4>;
	let mut v386: R<2>;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v392: bool;
	let mut v597: u32;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v407: bool;
	let mut v394: R<2>;
	let mut v601: u16;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: u32;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v632: R<2>;
	let mut v637: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: f32;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v624: u32;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v565: R<2>;
	let mut v567: R<2>;
	let mut v571: R<4>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v420: R<2>;
	let mut v422: R<4>;
	let mut v424: R<4>;
	let mut v425: u64;
	let mut v427: R<4>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v438: R<2>;
	let mut v442: R<2>;
	let mut v447: R<2>;
	let mut v452: R<2>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v508: R<2>;
	let mut v463: R<2>;
	let mut v467: R<2>;
	let mut v472: R<2>;
	let mut v477: R<2>;
	let mut v482: R<2>;
	let mut v487: R<2>;
	let mut v492: R<2>;
	let mut v497: R<2>;
	let mut v502: R<2>;
	let mut v506: R<2>;
	let mut v591: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v529: R<4>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v539: R<2>;
	let mut v545: R<2>;
	let mut v548: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v560: u32;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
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
		v111 = bsl_r(v20, { let w0 = words2(v110); let w1 = words2(splat(v109 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v112 = bsl_r(v20, { let w0 = words2(v110); let w1 = words2(splat(v109 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v114 = add_r(splat(v103.wrapping_mul(v109) as u32), v111);
		v116 = (((v22.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v117 = v64.checked_div(v66).unwrap_or(0);
		v118 = bsl_r(v20, { let w0 = words2(v114); let w1 = words2(splat(v117 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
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
						v159 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(0u64), v120[0], v120[1]);
						v162 = v159;
						break 'b20;
					} else {
						v162 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v166 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(32u64), v120[0], v120[1]);
						v169 = v166;
						break 'b28;
					} else {
						v169 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					if ((2u32 < v68)) {
						v173 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(64u64), v120[0], v120[1]);
						v176 = v173;
						break 'b35;
					} else {
						v176 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					if ((3u32 < v68)) {
						v180 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(96u64), v120[0], v120[1]);
						v183 = v180;
						break 'b46;
					} else {
						v183 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					if ((4u32 < v68)) {
						v187 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(128u64), v120[0], v120[1]);
						v190 = v187;
						break 'b58;
					} else {
						v190 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v194 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(160u64), v120[0], v120[1]);
						v197 = v194;
						break 'b71;
					} else {
						v197 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v201 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(192u64), v120[0], v120[1]);
						v204 = v201;
						break 'b83;
					} else {
						v204 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v208 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(224u64), v120[0], v120[1]);
						v211 = v208;
						break 'b89;
					} else {
						v211 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v214 = bsl_r(v141, orr_r(v162, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v217 = bsl_r(v141, orr_r(v176, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v183.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v220 = bsl_r(v141, orr_r(v190, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v197.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v223 = bsl_r(v141, orr_r(v204, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v211.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v137)) {
					'b97: {
						if ((8u32 < v68)) {
							v230 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(256u64), v120[0], v120[1]);
							v233 = v230;
							break 'b97;
						} else {
							v233 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						if ((9u32 < v68)) {
							v237 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(288u64), v120[0], v120[1]);
							v240 = v237;
							break 'b100;
						} else {
							v240 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v244 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(320u64), v120[0], v120[1]);
							v247 = v244;
							break 'b103;
						} else {
							v247 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v251 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(352u64), v120[0], v120[1]);
							v254 = v251;
							break 'b106;
						} else {
							v254 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v258 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(384u64), v120[0], v120[1]);
							v261 = v258;
							break 'b109;
						} else {
							v261 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v265 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(416u64), v120[0], v120[1]);
							v268 = v265;
							break 'b112;
						} else {
							v268 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v272 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(448u64), v120[0], v120[1]);
							v275 = v272;
							break 'b115;
						} else {
							v275 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v279 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v141[0], v141[1], v22.wrapping_add(480u64), v120[0], v120[1]);
							v282 = v279;
							break 'b118;
						} else {
							v282 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v285 = bsl_r(v141, orr_r(v233, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v240.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v288 = bsl_r(v141, orr_r(v247, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v254.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v291 = bsl_r(v141, orr_r(v261, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v268.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v294 = bsl_r(v141, orr_r(v275, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v282.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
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
				v300 = { let v = words2(v298); let l = words2(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v302 = v300;
				v305 = { let v = words2(v149); let l = words2(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v307 = v305;
				v310 = { let v = words2(v150); let l = words2(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v312 = v310;
				v315 = { let v = words2(v151); let l = words2(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v317 = v315;
				if ((!v137)) {
					v335 = { let v = words2(v152); let l = words2(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v337 = v335;
					v340 = { let v = words2(v153); let l = words2(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v342 = v340;
					v345 = { let v = words2(v154); let l = words2(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v347 = v345;
					v350 = { let v = words2(v155); let l = words2(v299); let b = bits(&v132); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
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
				v359 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v330, v355), 4);
				v363 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v330, v118), 4);
				v364 = add_r(v363, v112);
				(v370, v371, v372, v373, v374) = (v330, v364, v41, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				'l33: loop {
					v375 = any(&v370);
					if v375 {
						v378 = clt_r(v371, v359);
						v379 = and_r(v370, v378);
						v380 = any(&v379);
						if v380 {
							v384 = mul64(cat_w(v371, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v386 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v379, v371), 4);
							(v389, v390, v391) = (v379, 0u32, v386);
							'l47: loop {
								'b61: {
									v392 = any(&v389);
									if v392 {
										'b66: {
											v407 = (v390 < v70);
											if v407 {
												v411 = bsl_r(v389, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v391.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v407 { u32::MAX } else { 0 }));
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
												v422 = mul64(cat_w(v420, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
												v424 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v416, v420), 8);
												v425 = v27.wrapping_add(8u64);
												v427 = ld_u64((0u64.wrapping_add((v425 as u64))) as *const u8, ix_on(v416, v420), 8);
												v428 = lo::<2, 4>(v424);
												v430 = lo::<2, 4>(shr64(v424, (32u64 as u32) % 64));
												v431 = lo::<2, 4>(v427);
												v433 = lo::<2, 4>(shr64(v427, (32u64 as u32) % 64));
												v434 = and_r(v428, splat(65535u32 as u32));
												v435 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v137 {
													v438 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v434.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v442 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v438, splat(0u32 as u32)), splat(1))), v321);
													v447 = orr_r(v442, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v438, splat(1u32 as u32)), splat(1))), v322));
													v452 = orr_r(v447, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v438, splat(2u32 as u32)), splat(1))), v323));
													v457 = orr_r(v452, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v438, splat(3u32 as u32)), splat(1))), v324));
													v461 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v457.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v434, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v508 = v461;
													break 'b84;
												} else {
													v463 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v434.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v467 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v463, splat(0u32 as u32)), splat(1))), v321);
													v472 = orr_r(v467, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v463, splat(1u32 as u32)), splat(1))), v322));
													v477 = orr_r(v472, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v463, splat(2u32 as u32)), splat(1))), v323));
													v482 = orr_r(v477, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v463, splat(3u32 as u32)), splat(1))), v324));
													v487 = orr_r(v482, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v463, splat(4u32 as u32)), splat(1))), v325));
													v492 = orr_r(v487, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v463, splat(5u32 as u32)), splat(1))), v326));
													v497 = orr_r(v492, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v463, splat(6u32 as u32)), splat(1))), v327));
													v502 = orr_r(v497, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v463, splat(7u32 as u32)), splat(1))), v328));
													v506 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v502.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v434, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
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
												v520 = cne_r(orr_r(v513, and_r(v516, and_r(v515, splat(1)))), R([vdupq_n_u32(0); 2]));
												v522 = ceq_r(v435, splat(2u32 as u32));
												v523 = and_r(v416, v522);
												v524 = any(&v523);
												if v524 {
													v529 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v430, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v531 = and_r(v508, splat(0xffff));
													v532 = clt_r(v531, splat(512u32 as u32));
													v533 = v532;
													v534 = and_r(v523, v533);
													v539 = lda_u32(add64(v529, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v531.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v534);
													v545 = bsl_r(v523, and_r(v532, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v539.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v531, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v520);
													v548 = v545;
													break 'b90;
												} else {
													v548 = v520;
													break 'b90;
												}
											}
											v550 = sub_r(R([vdupq_n_u32(0); 2]), and_r(v548, splat(1)));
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
									v397 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v394.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v398 = and_r(v395, v397);
									v399 = f32::from_bits(2143289344u32 as u32);
									v400 = bsl_r(v398, splat(v399.to_bits()), v373);
									v401 = bsl_r(v398, splat(v399.to_bits()), v374);
									v402 = orr_r(v372, v398);
									v403 = bic_r(v395, v402);
									v404 = bic_r(v403, v131);
									v405 = any(&v404);
									if v405 {
										v565 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v394, splat((1i64 as i32) as u32)));
										v567 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v404, v371), 4);
										v571 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v404, v565), 8);
										v574 = ((lo::<2, 4>(v571)));
										v575 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v567.0[r], v574.0[r], v401.0[r])));
										v576 = bsl_r(v404, v575, v401);
										v580 = ((lo::<2, 4>(shr64(v571, (32u64 as u32) % 64))));
										v581 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v567.0[r], v580.0[r], v400.0[r])));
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
							v605 = { let v = words2(v603); let l = words2(splat(v604 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v607 = v605;
							v608 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v598.0[r], v607.0[r])));
							v609 = v599;
							v611 = { let v = words2(v609); let l = words2(splat(v604 as u32)); let b = bits(&v132); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							v613 = v611;
							v614 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v599.0[r], v613.0[r])));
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
				{ let i = words2(v632); stj_u32(v141, v616, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v637 = add_r(v632, splat(1u32 as u32));
				{ let i = words2(v637); stj_u32(v141, v617, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `predictValuesForestKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn i1d3931313fe0c2c6(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i7c63d96f3d365202(cx, k, st),
		1 => i99ab5d9d8c199971(cx, k, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i207607bf6dcf9732(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<2>;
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
	let mut v42: R<2>;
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
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v130: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v502: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v297: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: u32;
	let mut v305: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v306: bool;
	let mut v320: bool;
	let mut v308: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: f32;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v476: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v335: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v363: R<2>;
	let mut v368: R<2>;
	let mut v372: R<2>;
	let mut v419: R<2>;
	let mut v374: R<2>;
	let mut v378: R<2>;
	let mut v383: R<2>;
	let mut v388: R<2>;
	let mut v393: R<2>;
	let mut v398: R<2>;
	let mut v403: R<2>;
	let mut v408: R<2>;
	let mut v413: R<2>;
	let mut v417: R<2>;
	let mut v498: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v440: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v450: R<2>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v471: u32;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	'b5: {
		v19 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v42 = R([vdupq_n_u32(0); 2]);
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
		v112 = { let w0 = words2(v111); let w1 = words2(splat(v110 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v113 = { let w0 = words2(v111); let w1 = words2(splat(v110 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = { let w0 = words2(v115); let w1 = words2(splat(v116 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
		v119 = sub_r(v115, mul_r(v117, splat(v116 as u32)));
		v121 = add_r(mul_r(v119, splat(v67 as u32)), v117);
		v123 = (((v21.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v124 = clt_r(v115, splat(v65 as u32));
		v126 = and_r(v124, clt_r(v119, splat(v123 as u32)));
		v127 = v126;
		v128 = any(&v127);
		if v128 {
			'b15: {
				v130 = (v69 <= 8u32);
				if ((0u32 < v69)) {
					v139 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(0u64), v119[0], v119[1]);
					v142 = v139;
					break 'b15;
				} else {
					v142 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v146 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(32u64), v119[0], v119[1]);
					v149 = v146;
					break 'b21;
				} else {
					v149 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v153 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(64u64), v119[0], v119[1]);
					v156 = v153;
					break 'b24;
				} else {
					v156 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v160 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(96u64), v119[0], v119[1]);
					v163 = v160;
					break 'b27;
				} else {
					v163 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v167 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(128u64), v119[0], v119[1]);
					v170 = v167;
					break 'b30;
				} else {
					v170 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v174 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(160u64), v119[0], v119[1]);
					v177 = v174;
					break 'b33;
				} else {
					v177 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v181 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(192u64), v119[0], v119[1]);
					v184 = v181;
					break 'b36;
				} else {
					v184 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v188 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(224u64), v119[0], v119[1]);
					v191 = v188;
					break 'b39;
				} else {
					v191 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v193 = orr_r(v142, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v149.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v195 = orr_r(v156, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v163.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v197 = orr_r(v170, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v199 = orr_r(v184, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v191.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v130)) {
					'b45: {
						if ((8u32 < v69)) {
							v221 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(256u64), v119[0], v119[1]);
							v224 = v221;
							break 'b45;
						} else {
							v224 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v228 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(288u64), v119[0], v119[1]);
							v231 = v228;
							break 'b51;
						} else {
							v231 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v235 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(320u64), v119[0], v119[1]);
							v238 = v235;
							break 'b57;
						} else {
							v238 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v242 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(352u64), v119[0], v119[1]);
							v245 = v242;
							break 'b65;
						} else {
							v245 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v249 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(384u64), v119[0], v119[1]);
							v252 = v249;
							break 'b74;
						} else {
							v252 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v256 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(416u64), v119[0], v119[1]);
							v259 = v256;
							break 'b82;
						} else {
							v259 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v263 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(448u64), v119[0], v119[1]);
							v266 = v263;
							break 'b88;
						} else {
							v266 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v270 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v127[0], v127[1], v21.wrapping_add(480u64), v119[0], v119[1]);
							v273 = v270;
							break 'b93;
						} else {
							v273 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v275 = orr_r(v224, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v231.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v277 = orr_r(v238, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v245.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v279 = orr_r(v252, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v259.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v281 = orr_r(v266, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v205, v206, v207, v208) = (v275, v277, v279, v281);
					break 'b44;
				} else {
					(v205, v206, v207, v208) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v209 = add_r(v117, splat(1u32 as u32));
			v213 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v127, v209), 4);
			v217 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v127, v117), 4);
			v218 = add_r(v217, v113);
			(v283, v284, v285, v286, v287) = (v127, v218, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v288 = any(&v283);
				if v288 {
					v291 = clt_r(v284, v213);
					v292 = and_r(v283, v291);
					v293 = any(&v292);
					if v293 {
						v297 = mul64(cat_w(v284, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v299 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v292, v284), 4);
						v300 = v299;
						(v303, v304, v305) = (v292, 0u32, v300);
						'l56: loop {
							'b64: {
								v306 = any(&v303);
								if v306 {
									'b66: {
										v320 = (v304 < v71);
										if v320 {
											v325 = bsl_r(v303, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v305.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v320 { u32::MAX } else { 0 }));
											v328 = v325;
											break 'b66;
										} else {
											v328 = splat(if v320 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v329 = v328;
									v330 = and_r(v303, v329);
									v331 = any(&v330);
									if v331 {
										'b81: {
											v335 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v305.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32)))));
											v339 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v335), 4);
											v340 = add_r(v335, splat(1u32 as u32));
											v344 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v340), 4);
											v345 = and_r(v339, splat(65535u32 as u32));
											v346 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v339.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v130 {
												v349 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v353 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v349, splat(0u32 as u32)), splat(1))), v193);
												v358 = orr_r(v353, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v349, splat(1u32 as u32)), splat(1))), v195));
												v363 = orr_r(v358, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v349, splat(2u32 as u32)), splat(1))), v197));
												v368 = orr_r(v363, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v349, splat(3u32 as u32)), splat(1))), v199));
												v372 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v368.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v419 = v372;
												break 'b81;
											} else {
												v374 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v345.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v378 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v374, splat(0u32 as u32)), splat(1))), v193);
												v383 = orr_r(v378, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v374, splat(1u32 as u32)), splat(1))), v195));
												v388 = orr_r(v383, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v374, splat(2u32 as u32)), splat(1))), v197));
												v393 = orr_r(v388, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v374, splat(3u32 as u32)), splat(1))), v199));
												v398 = orr_r(v393, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v374, splat(4u32 as u32)), splat(1))), v205));
												v403 = orr_r(v398, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v374, splat(5u32 as u32)), splat(1))), v206));
												v408 = orr_r(v403, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v374, splat(6u32 as u32)), splat(1))), v207));
												v413 = orr_r(v408, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v374, splat(7u32 as u32)), splat(1))), v208));
												v417 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v413.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v345, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v419 = v417;
												break 'b81;
											}
										}
										'b87: {
											v420 = ceq_r(v346, splat(1u32 as u32));
											v421 = clt_r(v419, v344);
											v422 = and_r(v420, splat(1));
											v424 = and_r(v422, and_r(v421, splat(1)));
											v425 = ceq_r(v346, splat(0u32 as u32));
											v426 = ceq_r(v419, v344);
											v427 = and_r(v425, splat(1));
											v431 = cne_r(orr_r(v424, and_r(v427, and_r(v426, splat(1)))), R([vdupq_n_u32(0); 2]));
											v433 = ceq_r(v346, splat(2u32 as u32));
											v434 = and_r(v330, v433);
											v435 = any(&v434);
											if v435 {
												v440 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v344, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v442 = and_r(v419, splat(0xffff));
												v443 = clt_r(v442, splat(512u32 as u32));
												v444 = v443;
												v445 = and_r(v434, v444);
												v450 = lda_u32(add64(v440, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v442.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v445);
												v456 = bsl_r(v434, and_r(v443, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v450.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v442, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v431);
												v459 = v456;
												break 'b87;
											} else {
												v459 = v431;
												break 'b87;
											}
										}
										v462 = add_r(v335, sub_r(splat(3u32 as u32), and_r(v459, splat(1))));
										v466 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v330, v462), 4);
										v469 = bsl_r(v330, v466, v305);
										if v331 {
											v471 = v304.wrapping_add(1u32);
											(v303, v304, v305) = (v330, v471, v469);
											continue 'l56;
										} else {
											v308 = v469;
											break 'b64;
										}
									} else {
										v308 = v305;
										break 'b64;
									}
								} else {
									v308 = v305;
									break 'b64;
								}
							}
							'b73: {
								v309 = v308;
								v311 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v309.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v312 = and_r(v292, v311);
								v313 = f32::from_bits(2143289344u32 as u32);
								v314 = bsl_r(v312, splat(v313.to_bits()), v286);
								v315 = bsl_r(v312, splat(v313.to_bits()), v287);
								v316 = orr_r(v285, v312);
								v317 = bic_r(v292, v316);
								v318 = any(&v317);
								if v318 {
									v476 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v309, splat((1i64 as i32) as u32)));
									v478 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v317, v284), 4);
									v479 = mul_r(splat(2u32 as u32), v476);
									v483 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v317, v479), 4);
									v484 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v478.0[r], v483.0[r], v315.0[r])));
									v485 = bsl_r(v317, v484, v315);
									v486 = add_r(v479, splat(1u32 as u32));
									v490 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v317, v486), 4);
									v491 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v478.0[r], v490.0[r], v314.0[r])));
									v492 = bsl_r(v317, v491, v314);
									(v495, v496) = (v492, v485);
									break 'b73;
								} else {
									(v495, v496) = (v314, v315);
									break 'b73;
								}
							}
							if v318 {
								v498 = add_r(v284, splat(v73 as u32));
								(v283, v284, v285, v286, v287) = (v317, v498, v316, v495, v496);
								continue 'l46;
							} else {
								(v134, v135) = (v496, v495);
								break 'b14;
							}
						}
					} else {
						(v134, v135) = (v287, v286);
						break 'b14;
					}
				} else {
					(v134, v135) = (v287, v286);
					break 'b14;
				}
			}
		} else {
			(v134, v135) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v502 = mul_r(splat((2i64 as i32) as u32), v107);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(v502), splat64(4u64 as u64))), v134);
			staf_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v502, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v135);
			break 'b20;
		} else {
			break 'b20;
		}
	}
	(st.add(320) as *mut u32).write_unaligned(v73);
	(st.add(336) as *mut u32).write_unaligned(v110);
	(st.add(352) as *mut R<2>).write_unaligned(v112);
	(st.add(384) as *mut R<2>).write_unaligned(v113);
	(st.add(416) as *mut R<2>).write_unaligned(v121);
	(st.add(448) as *mut R<2>).write_unaligned(v126);
	(st.add(480) as *mut R<2>).write_unaligned(v127);
	(st.add(512) as *mut bool).write_unaligned(v128);
	(st.add(528) as *mut R<2>).write_unaligned(v134);
	(st.add(560) as *mut R<2>).write_unaligned(v135);
	return 1;
}

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i23c96af053c62e84(cx: Cx, k: R<2>) {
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

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn i256da6ce935674b8(cx: Cx) {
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
						v158 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(0u64), v120[0], v120[1]);
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v165 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(32u64), v120[0], v120[1]);
						v168 = v165;
						break 'b28;
					} else {
						v168 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b35: {
					if ((2u32 < v68)) {
						v172 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(64u64), v120[0], v120[1]);
						v175 = v172;
						break 'b35;
					} else {
						v175 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					if ((3u32 < v68)) {
						v179 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(96u64), v120[0], v120[1]);
						v182 = v179;
						break 'b46;
					} else {
						v182 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					if ((4u32 < v68)) {
						v186 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(128u64), v120[0], v120[1]);
						v189 = v186;
						break 'b58;
					} else {
						v189 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v193 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(160u64), v120[0], v120[1]);
						v196 = v193;
						break 'b71;
					} else {
						v196 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v200 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(192u64), v120[0], v120[1]);
						v203 = v200;
						break 'b83;
					} else {
						v203 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v207 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(224u64), v120[0], v120[1]);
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
							v229 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(256u64), v120[0], v120[1]);
							v232 = v229;
							break 'b97;
						} else {
							v232 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						if ((9u32 < v68)) {
							v236 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(288u64), v120[0], v120[1]);
							v239 = v236;
							break 'b100;
						} else {
							v239 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v243 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(320u64), v120[0], v120[1]);
							v246 = v243;
							break 'b103;
						} else {
							v246 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v250 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(352u64), v120[0], v120[1]);
							v253 = v250;
							break 'b106;
						} else {
							v253 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v257 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(384u64), v120[0], v120[1]);
							v260 = v257;
							break 'b109;
						} else {
							v260 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v264 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(416u64), v120[0], v120[1]);
							v267 = v264;
							break 'b112;
						} else {
							v267 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v271 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(448u64), v120[0], v120[1]);
							v274 = v271;
							break 'b115;
						} else {
							v274 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v278 = i18fff52e53cd0d72(cx, fp.wrapping_add(29696), v140[0], v140[1], v22.wrapping_add(480u64), v120[0], v120[1]);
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
				v358 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v329, v354), 4);
				v362 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v329, v118), 4);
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
							v385 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v378, v370), 4);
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
										v566 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v403, v370), 4);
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
				{ let i = words2(v631); stj_u32(v140, v615, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v636 = add_r(v631, splat(1u32 as u32));
				{ let i = words2(v636); stj_u32(v140, v616, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

