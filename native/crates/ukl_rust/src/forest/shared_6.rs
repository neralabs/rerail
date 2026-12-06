//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `predictValuesForest1LaneKernel`'s chunk of every lane.
pub(super) unsafe fn ib1c42bee78832759(cx: Cx) {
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
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v346: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v169: R<4>;
	let mut v384: R<2>;
	let mut v388: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v400: bool;
	let mut v178: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v654: u32;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v409: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v657: u32;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v434: bool;
	let mut v420: R<2>;
	let mut v659: u16;
	let mut v660: R<2>;
	let mut v661: R<4>;
	let mut v663: R<2>;
	let mut v664: R<4>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: u32;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v685: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v708: R<2>;
	let mut v711: R<4>;
	let mut v712: R<2>;
	let mut v714: R<2>;
	let mut v717: R<4>;
	let mut v718: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: f32;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v700: u32;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v616: R<2>;
	let mut v617: R<4>;
	let mut v619: R<2>;
	let mut v624: R<4>;
	let mut v625: R<2>;
	let mut v627: R<2>;
	let mut v628: R<4>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v447: R<4>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v456: R<4>;
	let mut v457: u64;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: bool;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v474: R<4>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v483: R<2>;
	let mut v488: R<2>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v504: R<2>;
	let mut v558: R<2>;
	let mut v506: R<4>;
	let mut v508: R<4>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v515: R<2>;
	let mut v520: R<2>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v536: R<2>;
	let mut v541: R<2>;
	let mut v546: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v556: R<2>;
	let mut v651: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v579: R<4>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v589: R<2>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v231: R<4>;
	let mut v611: u32;
	let mut v236: R<2>;
	let mut v239: R<2>;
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
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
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
						v158 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(0u64), v120[0], v120[1]);
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat(0u32 as u32);
						break 'b20;
					}
				}
				'b28: {
					if ((1u32 < v68)) {
						v165 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(32u64), v120[0], v120[1]);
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
						v173 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(64u64), v120[0], v120[1]);
						v176 = v173;
						break 'b35;
					} else {
						v176 = splat(0u32 as u32);
						break 'b35;
					}
				}
				'b46: {
					{ let v = v176; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v178 = fla((fp as u64).wrapping_add(20480), 4);
					if ((3u32 < v68)) {
						v182 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(96u64), v120[0], v120[1]);
						v185 = v182;
						break 'b46;
					} else {
						v185 = splat(0u32 as u32);
						break 'b46;
					}
				}
				'b58: {
					{ let v = v185; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					if ((4u32 < v68)) {
						v190 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(128u64), v120[0], v120[1]);
						v193 = v190;
						break 'b58;
					} else {
						v193 = splat(0u32 as u32);
						break 'b58;
					}
				}
				'b71: {
					if ((5u32 < v68)) {
						v197 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(160u64), v120[0], v120[1]);
						v200 = v197;
						break 'b71;
					} else {
						v200 = splat(0u32 as u32);
						break 'b71;
					}
				}
				'b83: {
					if ((6u32 < v68)) {
						v204 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(192u64), v120[0], v120[1]);
						v207 = v204;
						break 'b83;
					} else {
						v207 = splat(0u32 as u32);
						break 'b83;
					}
				}
				'b89: {
					if ((7u32 < v68)) {
						v211 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(224u64), v120[0], v120[1]);
						v214 = v211;
						break 'b89;
					} else {
						v214 = splat(0u32 as u32);
						break 'b89;
					}
				}
				v217 = bsl_r(v140, orr_r(v161, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v168.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v218 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
				v219 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
				v222 = bsl_r(v140, orr_r(v218, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v219.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v225 = bsl_r(v140, orr_r(v193, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v200.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				v228 = bsl_r(v140, orr_r(v207, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v214.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
				if ((!v136)) {
					'b97: {
						v231 = fla((fp as u64).wrapping_add(21760), 4);
						if ((8u32 < v68)) {
							v236 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(256u64), v120[0], v120[1]);
							v239 = v236;
							break 'b97;
						} else {
							v239 = splat(0u32 as u32);
							break 'b97;
						}
					}
					'b100: {
						{ let v = v239; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						if ((9u32 < v68)) {
							v244 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(288u64), v120[0], v120[1]);
							v247 = v244;
							break 'b100;
						} else {
							v247 = splat(0u32 as u32);
							break 'b100;
						}
					}
					'b103: {
						if ((10u32 < v68)) {
							v251 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(320u64), v120[0], v120[1]);
							v254 = v251;
							break 'b103;
						} else {
							v254 = splat(0u32 as u32);
							break 'b103;
						}
					}
					'b106: {
						if ((11u32 < v68)) {
							v258 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(352u64), v120[0], v120[1]);
							v261 = v258;
							break 'b106;
						} else {
							v261 = splat(0u32 as u32);
							break 'b106;
						}
					}
					'b109: {
						if ((12u32 < v68)) {
							v265 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(384u64), v120[0], v120[1]);
							v268 = v265;
							break 'b109;
						} else {
							v268 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b112: {
						if ((13u32 < v68)) {
							v272 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(416u64), v120[0], v120[1]);
							v275 = v272;
							break 'b112;
						} else {
							v275 = splat(0u32 as u32);
							break 'b112;
						}
					}
					'b115: {
						if ((14u32 < v68)) {
							v279 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(448u64), v120[0], v120[1]);
							v282 = v279;
							break 'b115;
						} else {
							v282 = splat(0u32 as u32);
							break 'b115;
						}
					}
					'b118: {
						if ((15u32 < v68)) {
							v286 = i66cf9dbff1180a05(cx, fp.wrapping_add(25600), v140[0], v140[1], v22.wrapping_add(480u64), v120[0], v120[1]);
							v289 = v286;
							break 'b118;
						} else {
							v289 = splat(0u32 as u32);
							break 'b118;
						}
					}
					v290 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
					v293 = bsl_r(v140, orr_r(v290, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v247.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v296 = bsl_r(v140, orr_r(v254, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v261.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v299 = bsl_r(v140, orr_r(v268, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v275.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
					v302 = bsl_r(v140, orr_r(v282, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v289.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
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
				{ let v = v304; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v308 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
				v309 = v308;
				v310 = v305;
				v311 = { let v = words2(v309); let l = words2(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v313 = v311;
				{ let v = v148; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v316 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
				v318 = { let v = words2(v316); let l = words2(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v320 = v318;
				{ let v = v149; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v323 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
				v325 = { let v = words2(v323); let l = words2(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v327 = v325;
				{ let v = v150; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v330 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
				v332 = { let v = words2(v330); let l = words2(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
				v334 = v332;
				if ((!v136)) {
					{ let v = v151; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v356 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
					v358 = { let v = words2(v356); let l = words2(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v360 = v358;
					{ let v = v152; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v363 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
					v365 = { let v = words2(v363); let l = words2(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v367 = v365;
					{ let v = v153; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v370 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
					v372 = { let v = words2(v370); let l = words2(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
					v374 = v372;
					{ let v = v154; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v377 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
					v379 = { let v = words2(v377); let l = words2(v310); let b = bits(&v131); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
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
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v348 = fla((fp as u64).wrapping_add(20480), 4);
			{ let v = splat(f32::from_bits(0u32).to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v350 = v123;
			v351 = and_r(v131, v350);
			v352 = any(&v351);
			if v352 {
				v384 = add_r(v118, splat(1u32 as u32));
				v388 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v351, v384), 4);
				v392 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v351, v118), 4);
				v393 = add_r(v392, v112);
				(v397, v398, v399) = (v351, v393, v41);
				'l33: loop {
					v400 = any(&v397);
					if v400 {
						v403 = clt_r(v398, v388);
						v404 = and_r(v397, v403);
						v405 = any(&v404);
						if v405 {
							v409 = mul64(cat_w(v398, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v411 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v404, v398), 4);
							v412 = v411;
							(v415, v416, v417) = (v404, 0u32, v412);
							'l47: loop {
								'b61: {
									v418 = any(&v415);
									if v418 {
										'b66: {
											v434 = (v416 < v70);
											if v434 {
												v439 = bsl_r(v415, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v417.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v434 { u32::MAX } else { 0 }));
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
												{ let v = v417; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v444, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v451 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
												v452 = mul_r(v451, splat(2u32 as u32));
												v456 = ld_u64((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v444, v452), 8);
												v457 = v27.wrapping_add(8u64);
												v458 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
												v459 = mul_r(v458, splat(2u32 as u32));
												v463 = ld_u64((0u64.wrapping_add((v457 as u64))) as *const u8, ix_on(v444, v459), 8);
												v464 = lo::<2, 4>(v456);
												v466 = lo::<2, 4>(shr64(v456, (32u64 as u32) % 64));
												v467 = lo::<2, 4>(v463);
												v469 = lo::<2, 4>(shr64(v463, (32u64 as u32) % 64));
												v470 = and_r(v464, splat(65535u32 as u32));
												v471 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v464.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
												if v136 {
													v474 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v470; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v444, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v476 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v341; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v444, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v478 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
													v479 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v478.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v483 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v479, splat(0u32 as u32)), splat(1))), v338);
													v488 = orr_r(v483, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v479, splat(1u32 as u32)), splat(1))), v339));
													v493 = orr_r(v488, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v479, splat(2u32 as u32)), splat(1))), v340));
													v496 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v479, splat(3u32 as u32)), splat(1)));
													v497 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
													v499 = orr_r(v493, and_r(v496, v497));
													v500 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
													v504 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v499.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v500, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v558 = v504;
													break 'b84;
												} else {
													v506 = fla((fp as u64).wrapping_add(25600), 4);
													{ let v = v470; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v444, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v508 = fla((fp as u64).wrapping_add(26624), 4);
													{ let v = v341; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v444, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v510 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
													v511 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v510.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v515 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(0u32 as u32)), splat(1))), v338);
													v520 = orr_r(v515, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(1u32 as u32)), splat(1))), v339));
													v525 = orr_r(v520, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(2u32 as u32)), splat(1))), v340));
													v528 = sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(3u32 as u32)), splat(1)));
													v529 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
													v531 = orr_r(v525, and_r(v528, v529));
													v536 = orr_r(v531, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(4u32 as u32)), splat(1))), v342));
													v541 = orr_r(v536, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(5u32 as u32)), splat(1))), v343));
													v546 = orr_r(v541, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(6u32 as u32)), splat(1))), v344));
													v551 = orr_r(v546, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v511, splat(7u32 as u32)), splat(1))), v345));
													v552 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
													v556 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v551.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v552, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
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
												v570 = cne_r(orr_r(v563, and_r(v566, and_r(v565, splat(1)))), R([vdupq_n_u32(0); 2]));
												v572 = ceq_r(v471, splat(2u32 as u32));
												v573 = and_r(v444, v572);
												v574 = any(&v573);
												if v574 {
													v579 = add64(splat64(v28 as u64), mul64(cat_w(mul_r(v466, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v581 = and_r(v558, splat(0xffff));
													v582 = clt_r(v581, splat(512u32 as u32));
													v583 = v582;
													v584 = and_r(v573, v583);
													v589 = lda_u32(add64(v579, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v581.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v584);
													v595 = bsl_r(v573, and_r(v582, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v589.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v581, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v570);
													v598 = v595;
													break 'b90;
												} else {
													v598 = v570;
													break 'b90;
												}
											}
											v600 = sub_r(R([vdupq_n_u32(0); 2]), and_r(v598, splat(1)));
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
									v424 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v422.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v425 = and_r(v421, v424);
									v426 = f32::from_bits(2143289344u32 as u32);
									{ let v = splat(v426.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v425, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									{ let v = splat(v426.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v425, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v429 = orr_r(v399, v425);
									v430 = bic_r(v421, v429);
									v431 = bic_r(v430, v130);
									v432 = any(&v431);
									if v432 {
										v616 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v422, splat((1i64 as i32) as u32)));
										v617 = fla((fp as u64).wrapping_add(21760), 4);
										v619 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v431, v398), 4);
										{ let v = v619; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v431, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v624 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v431, v616), 8);
										v625 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
										v627 = (lo::<2, 4>(v624));
										v628 = fla((fp as u64).wrapping_add(25600), 4);
										{ let v = v627; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v431, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v630 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
										v631 = v630;
										v632 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
										v633 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v625.0[r], v631.0[r], v632.0[r])));
										{ let v = v633; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v431, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v635 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r))));
										{ let v = ((lo::<2, 4>(shr64(v624, (32u64 as u32) % 64)))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v431, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v640 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
										v641 = v640;
										v642 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
										v643 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v635.0[r], v641.0[r], v642.0[r])));
										{ let v = v643; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v431, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
							v660 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
							v661 = fla((fp as u64).wrapping_add(25600), 4);
							{ let v = v660; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v663 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
							v664 = fla((fp as u64).wrapping_add(26624), 4);
							{ let v = v663; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v666 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
							v667 = v666;
							v668 = v667;
							v669 = (v659 as u32);
							v670 = { let v = words2(v668); let l = words2(splat(v669 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let v = v670; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v673 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
							v674 = v673;
							v675 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v675.0[r], v674.0[r]))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v678 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = v678; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v680 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(25600)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = v680; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v682 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
							v683 = v682;
							v685 = { let v = words2(v683); let l = words2(splat(v669 as u32)); let b = bits(&v131); let f = |j: usize| { let s = ((j as u32).wrapping_add(l[j]) as usize) % 32; if (j as u32).wrapping_add(l[j]) < 32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
							{ let v = v685; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v688 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(26624)).wrapping_add(0) as *const u32).add(4 * r))));
							v689 = v688;
							v690 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
							{ let v = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v690.0[r], v689.0[r]))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v131, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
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
				v711 = add64(splat64(v33 as u64), mul64(cat_w(v708, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v712 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20224)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let i = words2(v708); stj_u32(v140, v712, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v714 = add_r(v708, splat(1u32 as u32));
				v717 = add64(splat64(v33 as u64), mul64(cat_w(v714, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v718 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20480)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let i = words2(v714); stj_u32(v140, v718, |j| ((0u64.wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `predictForestKernel`'s region 1 (Split(648, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ib695c9a14d4e93ae(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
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
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v658: R<2>;
	let mut v663: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v672: u32;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v692: R<2>;
	let mut v697: R<2>;
	let mut v677: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v708: u32;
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
			v658 = mul_r(splat(2u32 as u32), v116);
			{ let i = words2(v658); stj_u32(v119, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v663 = add_r(v658, splat(1u32 as u32));
			{ let i = words2(v663); stj_u32(v119, v127, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v654 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v655 = and_r(v13, v654);
		v656 = any(&v655);
		if v656 {
			'b11: {
				if v656 {
					if ((0u32 < v66)) {
						(v672, v673, v674) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v677 = mul_r(splat(2u32 as u32), add_r(splat(v672.wrapping_mul(v105) as u32), v107));
							v681 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v655, v677), 4);
							v682 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v673.0[r], v681.0[r])));
							v683 = add_r(v677, splat(1u32 as u32));
							v687 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v655, v683), 4);
							v688 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v674.0[r], v687.0[r])));
							if v656 {
								v708 = v672.wrapping_add(1u32);
								if v656 {
									if ((v708 < v66)) {
										(v672, v673, v674) = (v708, v682, v688);
										continue 'l12;
									} else {
										(v690, v691) = (v682, v688);
										break 'b11;
									}
								} else {
									(v690, v691) = (v682, v688);
									break 'b11;
								}
							} else {
								(v690, v691) = (v682, v688);
								break 'b11;
							}
						}
					} else {
						(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v692 = mul_r(splat(2u32 as u32), v116);
			{ let i = words2(v692); stj_u32(v655, v690, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v697 = add_r(v692, splat(1u32 as u32));
			{ let i = words2(v697); stj_u32(v655, v691, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
pub(super) unsafe fn ib8ee2c22ed2581d6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v9: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v106: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v96: u32;
	let mut v101: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: bool;
	let mut v145: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u16;
	let mut v147: u32;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u16;
	let mut v158: u16;
	let mut v159: u32;
	let mut v163: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v191: u32;
	let mut v192: R<4>;
	let mut v197: i32;
	let mut v198: bool;
	let mut v205: R<2>;
	let mut v208: R<4>;
	let mut v211: R<4>;
	let mut v218: u64;
	let mut v221: u16;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v227: i32;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v592: u32;
	let mut v260: R<2>;
	let mut v258: R<2>;
	let mut v598: u32;
	let mut v261: R<4>;
	let mut v262: f32;
	let mut v264: i16;
	let mut v265: R<4>;
	let mut v269: R<4>;
	let mut v271: R<4>;
	let mut v273: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v549: R<2>;
	let mut v550: u32;
	let mut v551: R<4>;
	let mut v552: u32;
	let mut v554: u32;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: u32;
	let mut v543: u32;
	let mut v600: u32;
	let mut v603: u32;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v545: u16;
	let mut v610: u32;
	let mut v608: u32;
	let mut v604: u32;
	let mut v324: u32;
	let mut v322: R<2>;
	let mut v571: R<4>;
	let mut v574: u32;
	let mut v575: R<2>;
	let mut v568: u32;
	let mut v611: u32;
	let mut v613: bool;
	let mut v292: u32;
	let mut v293: R<2>;
	let mut v365: bool;
	let mut v582: bool;
	let mut v621: bool;
	let mut v616: u32;
	let mut v618: u32;
	let mut v619: bool;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v622: bool;
	let mut v330: u32;
	let mut v348: R<4>;
	let mut v352: R<4>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v378: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v385: R<4>;
	let mut v389: R<2>;
	let mut v634: u64;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v413: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v469: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v487: R<4>;
	let mut v490: R<4>;
	let mut v493: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v645: u32;
	let mut v394: u32;
	let mut v395: R<2>;
	let mut v396: u32;
	let mut v401: u32;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: u32;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v441: R<2>;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v448: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v648: u16;
	let mut v649: u32;
	let mut v650: u32;
	let mut v665: u32;
	let mut v666: u32;
	let mut v422: R<2>;
	let mut v451: u32;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v651: i32;
	let mut v656: R<2>;
	let mut v657: R<4>;
	let mut v659: R<4>;
	let mut v660: R<2>;
	let mut v662: R<2>;
	let mut v663: bool;
	let mut v667: R<4>;
	let mut v668: R<2>;
	let mut v892: R<2>;
	let mut v953: u64;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v453: u64;
	let mut v454: R<4>;
	let mut v456: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v893: bool;
	let mut v959: u32;
	let mut v957: u32;
	let mut v461: u32;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v703: R<4>;
	let mut v705: R<4>;
	let mut v707: R<2>;
	let mut v708: R<4>;
	let mut v711: R<4>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<4>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<4>;
	let mut v733: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v680: u32;
	let mut v681: i32;
	let mut v683: R<2>;
	let mut v684: u32;
	let mut v685: R<4>;
	let mut v686: u32;
	let mut v688: u32;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: u32;
	let mut v695: bool;
	let mut v899: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v776: u32;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v783: R<4>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v789: R<2>;
	let mut v790: R<4>;
	let mut v791: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: bool;
	let mut v906: R<2>;
	let mut v910: R<2>;
	let mut v911: R<4>;
	let mut v896: u32;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v970: R<2>;
	let mut v972: R<2>;
	let mut v974: R<2>;
	let mut v976: R<2>;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v758: bool;
	let mut v812: R<4>;
	let mut v804: u32;
	let mut v805: u32;
	let mut v807: u16;
	let mut v919: R<2>;
	let mut v926: bool;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<4>;
	let mut v764: R<2>;
	let mut v765: R<4>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v821: bool;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: bool;
	let mut v824: R<4>;
	let mut v935: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v942: R<2>;
	let mut v836: R<4>;
	let mut v841: bool;
	let mut v849: R<2>;
	let mut v852: R<4>;
	let mut v854: R<2>;
	let mut v855: R<2>;
	let mut v856: u32;
	let mut v857: R<2>;
	let mut v860: R<2>;
	let mut v865: R<4>;
	let mut v866: R<2>;
	let mut v869: R<4>;
	let mut v874: R<4>;
	let mut v876: R<2>;
	let mut v879: R<4>;
	let mut v880: R<2>;
	let mut v884: R<2>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
		v10 = (*cx.argv.add(0) as u64);
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v39 = R([vdupq_n_u32(0); 2]);
		v40 = (cx.tg as u64).wrapping_add(32);
		v61 = (((v10 as u64)) as *const u32).read_unaligned();
		v63 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v10.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v10.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v75 = (((v10.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0)) {
			v78 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v82 = (((v31.wrapping_add((((v32 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v78 >= v82)) {
				return;
			} else {
				v87 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v92 = (((v31.wrapping_add((((v32.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v87 >= v92)) {
					return;
				} else {
					v96 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v101 = (((v31.wrapping_add((((v32.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v96 >= v101)) {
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
	v106 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v107 = iota(cx.lid0);
	v108 = and_r(v107, splat(0xffff));
	if ((v106 >= v61)) {
		return;
	} else {
		'b16: {
			v112 = (v106 as u64);
			v113 = v112.wrapping_mul(28u64);
			v114 = v11.wrapping_add(v113);
			v115 = v14.wrapping_add(v113);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v118 = (((v116 as u16)) as u32);
			if ((v118 != 0u32)) {
				v122 = (((v115.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v122 != 0u32)) {
					v128 = ceq_r(v108, splat(0u32 as u32));
					v129 = any(&v128);
					if v129 {
						(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b21: {
			v132 = (v118 == 0u32);
			if v132 {
				v145 = 1u32;
				break 'b21;
			} else {
				v141 = (((v115.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v141 as u16)) as u32);
				v145 = v143;
				break 'b21;
			}
		}
		v146 = (v145 as u16);
		v147 = (v146 as u32);
		if ((v147 == 0u32)) {
			v152 = ceq_r(v108, splat(0u32 as u32));
			v153 = any(&v152);
			if v153 {
				(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v156 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v158 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v159 = v106.wrapping_mul(v71);
				v163 = v15.wrapping_add((((v159.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v164 = (v159 as u64);
				v166 = v17.wrapping_add(v164.wrapping_mul(4u64));
				v168 = v22.wrapping_add(v164.wrapping_mul(8u64));
				v169 = v23.wrapping_add(v164);
				v173 = v24.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v174 = v164.wrapping_mul(2u64);
				v175 = v25.wrapping_add(v174);
				v176 = v26.wrapping_add(v174);
				v177 = v108;
				v179 = ceq_r(v177, splat(0u32 as u32));
				v180 = any(&v179);
				if v180 {
					'b31: {
						if v132 {
							(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v205 = { let b = bits(&v179); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
					(((v40.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words2(v205)[last(&v179)] as u32));
					v208 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v179, 8);
					{ let i = words2(iota(0)); stj_u32(v179, v205, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v211 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words2(iota(0)); stj_u32(v179, splat(v147 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v218 = v21.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v179) & 7] as *const u8, (v218 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v191 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v192 = fla((fp as u64).wrapping_add(27648), 8);
				st64n((fp as u64).wrapping_add(27648) as u64, splat64(v18.wrapping_add((((v191 as u64)).wrapping_mul(40u64))) as u64));
				v197 = (v146 as i32);
				v198 = ((0i64 as i32) < v197);
				if v198 {
					(v221, v222, v223, v224, v225, v226) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v227 = (v221 as i32);
							v230 = and_r(add_r(splat(v227 as u32), v108), splat(0xffff));
							v231 = v230;
							v233 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v231.0[r]), vreinterpretq_s32_u32(splat(v197 as u32).0[r]))));
							v234 = any(&v233);
							if v234 {
								'b45: {
									if v132 {
										v260 = splat(1u32 as u32);
										break 'b45;
									} else {
										v258 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v233, v230), 4);
										v260 = v258;
										break 'b45;
									}
								}
								'b61: {
									v261 = fla((fp as u64).wrapping_add(30208), 4);
									v262 = f32::from_bits(2139095040u32 as u32);
									{ let v = splat(v262.to_bits()); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v233, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v264 = ((-1i64 as i32) as i16);
									v265 = fla((fp as u64).wrapping_add(30976), 12);
									zrob((fp as u64).wrapping_add(30976), &v233, 12);
									zro(at((fp as u64).wrapping_add(30976), iota(0), 12), &v233, 8);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30976)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((fp as u64).wrapping_add(30980), 12);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30980)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v271 = fla((fp as u64).wrapping_add(30984), 12);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30984)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(31488), 12);
									zrob((fp as u64).wrapping_add(31488), &v233, 12);
									zro(at((fp as u64).wrapping_add(31488), iota(0), 12), &v233, 8);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31488)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v277 = fla((fp as u64).wrapping_add(31492), 12);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31492)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v279 = fla((fp as u64).wrapping_add(31496), 12);
									{ let i = words2(iota(0)); stj_u32(v233, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31496)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v282 = cne_r(v260, splat(0u32 as u32));
									v283 = and_r(v233, v282);
									v284 = any(&v283);
									if v284 {
										'b70: {
											if v284 {
												v324 = (v156 as u32);
												if ((0u32 < v324)) {
													(v292, v293) = (0u32, splat((-1i64 as i32) as u32));
													'l76: loop {
														v298 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v231, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
														v301 = add64(v298, splat64((((v292 as u64)).wrapping_mul(32u64)) as u64));
														v303 = lda_i16(add64(v301, splat64(6u64 as u64)), v283);
														v306 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v303.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
														v307 = and_r(v283, v306);
														v308 = bic_r(v283, v307);
														v309 = fla((fp as u64).wrapping_add(32768), 4);
														v310 = lda_u32(v301, v308);
														{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = v310; for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v308.0[r], v.0[r], o)); } }
														v312 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
														v313 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
														v315 = ({ let w0 = words2(v312); let w1 = words2(v313); regs2(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) < (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) });
														v316 = and_r(v308, v315);
														v317 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
														{ let v = v317; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v316, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v320 = bsl_r(v316, splat(((v292 as i32)) as u32), v293);
														if v284 {
															v330 = v292.wrapping_add(1u32);
															if v284 {
																if ((v330 < v324)) {
																	(v292, v293) = (v330, v320);
																	continue 'l76;
																} else {
																	v322 = v320;
																	break 'b70;
																}
															} else {
																v322 = v320;
																break 'b70;
															}
														} else {
															v322 = v320;
															break 'b70;
														}
													}
												} else {
													v322 = splat((-1i64 as i32) as u32);
													break 'b70;
												}
											} else {
												v322 = splat((-1i64 as i32) as u32);
												break 'b70;
											}
										}
										if v284 {
											v339 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v322.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v340 = and_r(v283, v339);
											v341 = any(&v340);
											if v341 {
												v348 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v231, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
												v352 = add64(v348, mul64(cat_w(v322, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
												v354 = lda_i16(add64(v352, splat64(4u64 as u64)), v340);
												v355 = bsl_r(v340, v354, splat(v264 as i32 as u32));
												v357 = lda_i16(add64(v352, splat64(6u64 as u64)), v340);
												v358 = bsl_r(v340, v357, splat(v264 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(30976), iota(0), 12), l64(add64(v352, splat64(8u64 as u64))), &v340, 12);
												cpy(at((fp as u64).wrapping_add(31488), iota(0), 12), l64(add64(v352, splat64(20u64 as u64))), &v340, 12);
												(v288, v289, v290) = (v322, v355, v358);
												break 'b61;
											} else {
												(v288, v289, v290) = (v322, splat(v264 as i32 as u32), splat(v264 as i32 as u32));
												break 'b61;
											}
										} else {
											(v288, v289, v290) = (v322, splat(v264 as i32 as u32), splat(v264 as i32 as u32));
											break 'b61;
										}
									} else {
										(v288, v289, v290) = (splat((-1i64 as i32) as u32), splat(v264 as i32 as u32), splat(v264 as i32 as u32));
										break 'b61;
									}
								}
								if v234 {
									'b88: {
										v365 = (v75 != 0u32);
										if v365 {
											v369 = bsl_r(v233, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v288.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v365 { u32::MAX } else { 0 }));
											v372 = v369;
											break 'b88;
										} else {
											v372 = splat(if v365 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v373 = v372;
										v374 = and_r(v233, v373);
										v378 = lda_u32(add64(splat64(v13 as u64), mul64(sx64(v289), splat64(4u64 as u64))), v374);
										v381 = and_r(v372, ceq_r(v378, splat(2u32 as u32)));
										v382 = and_r(v233, v381);
										v383 = any(&v382);
										if v383 {
											'b107: {
												v385 = fla((fp as u64).wrapping_add(32768), 4);
												{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v382.0[r], v.0[r], o)); } }
												if v383 {
													v415 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
													v416 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v382) as u64 * 4)) as *const u32).read_unaligned();
													if ((v416 < v69)) {
														(v391, v392, v393) = (v382, splat(0u32 as u32), v39);
														'l112: loop {
															v394 = v106.wrapping_mul(v69);
															v395 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
															v396 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v391) as u64 * 4)) as *const u32).read_unaligned();
															v401 = (((base_on(&v391, (v12.wrapping_add((((v394.wrapping_add(v396) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v404 = ceq_r(splat(v401 as u32), v288);
															v405 = and_r(v391, v404);
															v406 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
															v407 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v405) as u64 * 4)) as *const u32).read_unaligned();
															v408 = bsl_r(v405, splat(v407 as u32), v392);
															v409 = orr_r(v393, v405);
															v410 = bic_r(v391, v409);
															v411 = any(&v410);
															if v411 {
																v422 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
																{ let p = ((fp as u64).wrapping_add(32768)) as *mut u32; let v: R<2> = add_r(v422, splat(1u32 as u32)); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v410.0[r], v.0[r], o)); } }
																if v411 {
																	v427 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
																	v428 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v410) as u64 * 4)) as *const u32).read_unaligned();
																	if ((v428 < v69)) {
																		(v391, v392, v393) = (v410, v408, v409);
																		continue 'l112;
																	} else {
																		v413 = v408;
																		break 'b107;
																	}
																} else {
																	v413 = v408;
																	break 'b107;
																}
															} else {
																v413 = v408;
																break 'b107;
															}
														}
													} else {
														v413 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v413 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v383 {
												v435 = { let b = bits(&v382); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v29.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v436 = bsl_r(v382, v435, splat(4294967295u32 as u32));
												v441 = mul_r(add_r(mul_r(add_r(splat(v159 as u32), v230), splat(v69 as u32)), v413), splat(16u32 as u32));
												v444 = add64(splat64(v16 as u64), mul64(cat_w(v441, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v445 = mul_r(v436, splat(16u32 as u32));
												v448 = add64(splat64(v19 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												if v383 {
													v451 = 0u32;
													'l132: loop {
														v453 = ((v451 as u64)).wrapping_mul(4u64);
														v454 = add64(v448, splat64(v453 as u64));
														v456 = ld_u32((0u64.wrapping_add((v16 as u64)).wrapping_add((v453 as u64))) as *const u8, ix_on(v382, v441), 4);
														{ let i = words2(v445); stj_u32(v382, v456, |j| ((0u64.wrapping_add((v19 as u64)).wrapping_add((v453 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v383 {
															v461 = v451.wrapping_add(1u32);
															if v383 {
																if ((v461 < 16u32)) {
																	v451 = v461;
																	continue 'l132;
																} else {
																	v389 = v436;
																	break 'b103;
																}
															} else {
																v389 = v436;
																break 'b103;
															}
														} else {
															v389 = v436;
															break 'b103;
														}
													}
												} else {
													v389 = v436;
													break 'b103;
												}
											} else {
												v389 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v389 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v234 {
										v469 = ld64n((fp as u64).wrapping_add(27648) as u64);
										v472 = add64(v469, mul64(cat_w(v230, R([vdupq_n_u32(0); 2])), splat64(40u64 as u64)));
										v473 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
										sta_u32(v472, v233, v473);
										sta_u16(add64(v472, splat64(4u64 as u64)), v233, v289);
										sta_u16(add64(v472, splat64(6u64 as u64)), v233, v290);
										cpy(l64(add64(v472, splat64(8u64 as u64))), at((fp as u64).wrapping_add(30976), iota(0), 12), &v233, 12);
										cpy(l64(add64(v472, splat64(20u64 as u64))), at((fp as u64).wrapping_add(31488), iota(0), 12), &v233, 12);
										sta_u32(add64(v472, splat64(32u64 as u64)), v233, v260);
										sta_u32(add64(v472, splat64(36u64 as u64)), v233, v389);
										v487 = fla((fp as u64).wrapping_add(32768), 4);
										zrob((fp as u64).wrapping_add(32768), &v233, 4);
										{ let i = words2(iota(0)); stj_u16(v233, splat(v264 as i32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v490 = fla((fp as u64).wrapping_add(32770), 4);
										{ let i = words2(iota(0)); stj_u16(v233, splat(v264 as i32 as u32), |j| (((fp as u64).wrapping_add(32770)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v493 = add_r(splat(v191 as u32), v230);
										cpy(at(0u64.wrapping_add((v20 as u64)), v493, 4), at((fp as u64).wrapping_add(32768), iota(0), 4), &v233, 4);
										v499 = ceq_r(v289, splat((-1i64 as i32) as u32));
										v500 = v499;
										v501 = bic_r(v233, v500);
										v502 = ld_u32(((fp as u64).wrapping_add(30976)) as *const u8, iota(0), 12);
										v503 = ceq_r(v502, splat((0i64 as i32) as u32));
										v504 = v503;
										v505 = bic_r(v501, v504);
										v506 = ld_u32(((fp as u64).wrapping_add(30980)) as *const u8, iota(0), 12);
										v508 = orr_r(v503, ceq_r(v506, splat((0i64 as i32) as u32)));
										v509 = v508;
										v510 = and_r(v501, v509);
										v511 = ld_u32(((fp as u64).wrapping_add(31488)) as *const u8, iota(0), 12);
										v512 = ceq_r(v511, splat((0i64 as i32) as u32));
										v513 = v512;
										v514 = bic_r(v510, v513);
										v515 = ld_u32(((fp as u64).wrapping_add(31492)) as *const u8, iota(0), 12);
										v519 = orr_r(v499, and_r(v508, orr_r(v512, ceq_r(v515, splat((0i64 as i32) as u32)))));
										v520 = bsl_r(v233, v519, splat(if false { u32::MAX } else { 0 }));
										if ((v227 == (0i64 as i32))) {
											v524 = bsl_r(v233, v260, v222);
											v525 = bsl_r(v233, v519, v223);
											v527 = ceq_r(v520, R([vdupq_n_u32(0); 2]));
											v528 = and_r(v233, v527);
											v529 = any(&v528);
											if v529 {
												v532 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v533 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v534 = { let w0 = words2(v532); let w1 = words2(v533); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
												v536 = bsl_r(v528, v534, v224);
												v537 = ld_u32(((fp as u64).wrapping_add(30984)) as *const u8, iota(0), 12);
												v538 = ld_u32(((fp as u64).wrapping_add(31496)) as *const u8, iota(0), 12);
												v540 = bsl_r(v528, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v537.0[r]), vreinterpretq_s32_u32(v538.0[r])))), v225);
												(v247, v248, v249, v250, v251) = (v520, v524, v525, v536, v540);
												break 'b42;
											} else {
												(v247, v248, v249, v250, v251) = (v520, v524, v525, v224, v225);
												break 'b42;
											}
										} else {
											(v247, v248, v249, v250, v251) = (v520, v222, v223, v224, v225);
											break 'b42;
										}
									} else {
										(v247, v248, v249, v250, v251) = (splat(if false { u32::MAX } else { 0 }), v222, v223, v224, v225);
										break 'b42;
									}
								} else {
									(v247, v248, v249, v250, v251) = (splat(if false { u32::MAX } else { 0 }), v222, v223, v224, v225);
									break 'b42;
								}
							} else {
								(v247, v248, v249, v250, v251) = (splat(if false { u32::MAX } else { 0 }), v222, v223, v224, v225);
								break 'b42;
							}
						}
						'b55: {
							if ((v73 != 0u32)) {
								'b64: {
									v549 = v247;
									v550 = bits(&v549) as u32;
									v551 = fla((fp as u64).wrapping_add(30208), 4);
									v552 = (v550.count_ones() as u32);
									{ let v = splat(v552 as u32); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), v.0[r]); } }
									v554 = bits(&v549) as u32;
									v558 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v554 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
									v559 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
									v560 = (((fp as u64).wrapping_add(30208).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
									if v234 {
										'b73: {
											v563 = and_r(v233, v549);
											v564 = bic_r(v233, v549);
											v565 = any(&v563);
											if v565 {
												v571 = add64(splat64(v169 as u64), cat_w(v230, R([vdupq_n_u32(0); 2])));
												{ let i = words2(v230); stj_u8(v563, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v574 = v226.wrapping_add(0u32);
												v575 = add_r(splat(v574 as u32), v558);
												{ let i = words2(v575); stj_u16(v563, v230, |j| ((0u64.wrapping_add((v30 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v582 = any(&v564);
										if v582 {
											{ let i = words2(v230); stj_u8(v564, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v568 = v226.wrapping_add(v560);
								v543 = v568;
								break 'b55;
							} else {
								v543 = v226;
								break 'b55;
							}
						}
						v545 = (v227.wrapping_add((8i64 as i32)) as u16);
						if ((((v545 as i32)) < v197)) {
							(v221, v222, v223, v224, v225, v226) = (v545, v248, v249, v250, v251, v543);
							continue 'l34;
						} else {
							(v236, v237, v238, v239, v240) = (v543, v249, v248, v250, v251);
							break 'b35;
						}
					}
				} else {
					(v236, v237, v238, v239, v240) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v592 = v147.wrapping_sub(v236);
					if ((v592 == 0u32)) {
						v598 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v592 > v236)) {
								v600 = v592.wrapping_sub(v236);
								v603 = v600;
								break 'b58;
							} else {
								v603 = 0u32;
								break 'b58;
							}
						}
						v604 = v147.wrapping_add(v603);
						v598 = v604;
						break 'b48;
					}
				}
				'b67: {
					if v132 {
						v610 = 0u32;
						break 'b67;
					} else {
						v608 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v610 = v608;
						break 'b67;
					}
				}
				'b83: {
					v611 = v610.wrapping_add(v147);
					v613 = (v598 > ((v158 as u32)));
					if v613 {
						v621 = v613;
						break 'b83;
					} else {
						v616 = v611.wrapping_add(v598);
						v618 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v619 = (v616 > v618);
						v621 = v619;
						break 'b83;
					}
				}
				v622 = v621;
				if v622 {
					if v180 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v180 {
							v634 = v173.wrapping_add(0u64);
							(((v173.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v634 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v592 > 0u32)) {
							'b127: {
								if v198 {
									(v648, v649, v650) = (0u16, 0u32, 0u32);
									'l126: loop {
										'b144: {
											v651 = (v648 as i32);
											v656 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v651 as u32), v108), splat(0xffff)).0[r])))))), splat(0xffff));
											v657 = cat_w(v656, R([vdupq_n_u32(0); 2]));
											v659 = add64(splat64(v168 as u64), mul64(v657, splat64(8u64 as u64)));
											v660 = v656;
											v662 = R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v660.0[r]), vreinterpretq_s32_u32(splat(v197 as u32).0[r]))));
											v663 = any(&v662);
											if v663 {
												if ((v651 == (0i64 as i32))) {
													'b163: {
														v697 = bsl_r(v662, v237, splat(if true { u32::MAX } else { 0 }));
														v698 = v697;
														v699 = and_r(v662, v698);
														v700 = bic_r(v662, v698);
														v701 = any(&v699);
														if v701 {
															{ let i = words2(v656); stj_u32(v699, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v656); stj_u32(v699, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v749 = bsl_r(v700, v238, splat(0u32 as u32));
													v750 = bsl_r(v700, v239, splat(0u32 as u32));
													v751 = bsl_r(v700, v240, splat(if false { u32::MAX } else { 0 }));
													(v676, v677, v678, v679) = (v750, v697, v751, v749);
													break 'b144;
												} else {
													'b164: {
														v703 = ld64n((fp as u64).wrapping_add(27648) as u64);
														v705 = add64(v703, mul64(v657, splat64(40u64 as u64)));
														v707 = lda_i16(add64(v705, splat64(4u64 as u64)), v662);
														v708 = fla((fp as u64).wrapping_add(32512), 12);
														cpy(at((fp as u64).wrapping_add(32512), iota(0), 12), l64(add64(v705, splat64(8u64 as u64))), &v662, 12);
														v711 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), l64(add64(v705, splat64(20u64 as u64))), &v662, 12);
														v715 = ceq_r(v707, splat((-1i64 as i32) as u32));
														v716 = v715;
														v717 = bic_r(v662, v716);
														v718 = ld_u32(((fp as u64).wrapping_add(32512)) as *const u8, iota(0), 12);
														v719 = ceq_r(v718, splat((0i64 as i32) as u32));
														v720 = v719;
														v721 = bic_r(v717, v720);
														v722 = fla((fp as u64).wrapping_add(32516), 12);
														v723 = ld_u32(((fp as u64).wrapping_add(32516)) as *const u8, iota(0), 12);
														v725 = orr_r(v719, ceq_r(v723, splat((0i64 as i32) as u32)));
														v726 = v725;
														v727 = and_r(v717, v726);
														v728 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v729 = ceq_r(v728, splat((0i64 as i32) as u32));
														v730 = v729;
														v731 = bic_r(v727, v730);
														v732 = fla((fp as u64).wrapping_add(33028), 12);
														v733 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v738 = bsl_r(v662, orr_r(v715, and_r(v725, orr_r(v729, ceq_r(v733, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v739 = v738;
														v740 = and_r(v662, v739);
														v741 = bic_r(v662, v739);
														v742 = any(&v740);
														if v742 {
															{ let i = words2(v656); stj_u32(v740, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words2(v656); stj_u32(v740, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v758 = any(&v741);
													if v758 {
														v761 = lda_u32(add64(v705, splat64(32u64 as u64)), v741);
														v762 = bsl_r(v741, v761, splat(0u32 as u32));
														v763 = fla((fp as u64).wrapping_add(32520), 12);
														v764 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v765 = fla((fp as u64).wrapping_add(33032), 12);
														v766 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v767 = { let w0 = words2(v764); let w1 = words2(v766); regs2(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
														v769 = bsl_r(v741, v767, splat(0u32 as u32));
														v770 = ld_u32(((fp as u64).wrapping_add(32520)) as *const u8, iota(0), 12);
														v771 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v773 = bsl_r(v741, R(core::array::from_fn::<_, 2, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v770.0[r]), vreinterpretq_s32_u32(v771.0[r])))), splat(if false { u32::MAX } else { 0 }));
														(v676, v677, v678, v679) = (v769, v738, v773, v762);
														break 'b144;
													} else {
														(v676, v677, v678, v679) = (splat(0u32 as u32), v738, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
														break 'b144;
													}
												}
											} else {
												(v676, v677, v678, v679) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b144;
											}
										}
										'b167: {
											v680 = { let mut _a = v676.0[0]; for _r in 1..2 { _a = vaddq_u32(_a, v676.0[_r]); } vaddvq_u32(_a) };
											v681 = (v680 as i32);
											v683 = ceq_r(v677, R([vdupq_n_u32(0); 2]));
											v684 = bits(&v683) as u32;
											v685 = fla((fp as u64).wrapping_add(32768), 4);
											v686 = (v684.count_ones() as u32);
											{ let v: R<2> = splat(v686 as u32); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(32768)) as *mut u32).add(4 * r), v.0[r]); } }
											v688 = bits(&v683) as u32;
											v692 = R(core::array::from_fn::<_, 2, _>(|r| vpopcntq_u32(and_r(splat(v688 as u32), sub_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
											v693 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(32768)) as *const u32).add(4 * r))));
											v694 = (((fp as u64).wrapping_add(32768).wrapping_add(first(&v9) as u64 * 4)) as *const u32).read_unaligned();
											v695 = any(&v683);
											if v695 {
												'b173: {
													v776 = v649.wrapping_add(0u32);
													v777 = add_r(splat(v776 as u32), v692);
													v779 = clt_r(v777, splat(v236 as u32));
													v780 = and_r(v683, v779);
													v781 = bic_r(v683, v779);
													v783 = mul64(cat_w(v777, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
													v785 = ld_u16(base_on(&v780, 0u64.wrapping_add((v30 as u64))), ix_on(v780, v777), 2);
													v786 = v785;
													v789 = bsl_r(v781, add_r(splat(v147 as u32), sub_r(v777, splat(v236 as u32))), v786);
													v790 = add64(splat64(v175 as u64), v783);
													v791 = and_r(v789, splat(0xffff));
													{ let i = words2(v777); stj_u16(v683, v791, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words2(v777); stj_u16(v683, v656, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v795 = add_r(splat(1u32 as u32), v777);
													v797 = clt_r(v795, splat(255u32 as u32));
													v798 = and_r(v683, v797);
													v799 = bic_r(v683, v797);
													v800 = any(&v798);
													if v800 {
														v812 = add64(splat64(v169 as u64), cat_w(v789, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v789); stj_u8(v798, and_r(v795, splat(0xff)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words2(v795); stj_u16(v798, v791, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v821 = any(&v799);
													if v821 {
														v824 = add64(splat64(v169 as u64), cat_w(v789, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v789); stj_u8(v799, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v830 = ceq_r(v678, R([vdupq_n_u32(0); 2]));
													v831 = and_r(v683, v830);
													v832 = bic_r(v683, v830);
													v833 = any(&v831);
													if v833 {
														{ let i = words2(v656); stj_u32(v831, v660, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v836 = add64(v659, splat64(4u64 as u64));
														{ let i = words2(v656); stj_u32(v831, v789, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v841 = any(&v832);
													if v841 {
														{ let i = words2(v656); stj_u32(v832, v789, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words2(v656); stj_u32(v832, v660, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v849 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v683, v656), 8);
												v852 = add64(splat64(v166 as u64), mul64(sx64(v849), splat64(4u64 as u64)));
												v854 = ceq_r(v679, splat(0u32 as u32));
												v855 = bic_r(v683, v854);
												v856 = ((-1i64 as i32) as u32);
												v857 = R(core::array::from_fn::<_, 2, _>(|r| vclzq_u32(v679.0[r])));
												v860 = bsl_r(v855, sub_r(splat(31u32 as u32), v857), splat(v856 as u32));
												sta_u32(v852, v683, add_r(v679, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v860.0[r], vdupq_n_u32(31))))))));
												v865 = add64(v659, splat64(4u64 as u64));
												v866 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v683, v656), 8);
												v869 = add64(splat64(v166 as u64), mul64(sx64(v866), splat64(4u64 as u64)));
												sta_u32(v869, v683, add_r(v679, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v860.0[r], vdupq_n_u32(31))))))));
												v874 = fla((fp as u64).wrapping_add(34560), 4);
												zrob((fp as u64).wrapping_add(34560), &v683, 4);
												v876 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v683, v656), 8);
												{ let i = words2(iota(0)); stj_u16(v683, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v876.0[r])))))), |j| (((fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v879 = fla((fp as u64).wrapping_add(34562), 4);
												v880 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v683, v656), 8);
												{ let i = words2(iota(0)); stj_u16(v683, R(core::array::from_fn::<_, 2, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v880.0[r])))))), |j| (((fp as u64).wrapping_add(34562)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v884 = add_r(splat(v191 as u32), v656);
												cpy(at(0u64.wrapping_add((v20 as u64)), v884, 4), at((fp as u64).wrapping_add(34560), iota(0), 4), &v683, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v804 = v650.wrapping_add(((v681 as u32)));
										v805 = v649.wrapping_add(v694);
										v807 = (v651.wrapping_add((8i64 as i32)) as u16);
										if ((((v807 as i32)) < v197)) {
											(v648, v649, v650) = (v807, v805, v804);
											continue 'l126;
										} else {
											(v665, v666) = (v805, v804);
											break 'b127;
										}
									}
								} else {
									(v665, v666) = (0u32, 0u32);
									break 'b127;
								}
							}
							v667 = fla((fp as u64).wrapping_add(30208), 4);
							v668 = add_r(splat(v665 as u32), v177);
							{ let v = v668; for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), v.0[r]); } }
							v892 = v9;
							'l135: loop {
								'b158: {
									v893 = any(&v892);
									if v893 {
										v899 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
										v901 = clt_r(v899, splat(v236 as u32));
										v902 = and_r(v892, v901);
										v903 = any(&v902);
										if v903 {
											v906 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
											v910 = ld_u16((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v902, v906), 2);
											v911 = cat_w(v910, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v910); stj_u8(v902, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words2(v910); stj_u32(v902, splat(0u32 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v903 {
												v919 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
												{ let v = add_r(v919, splat(8u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v902, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v892 = v902;
												continue 'l135;
											} else {
												break 'b158;
											}
										} else {
											break 'b158;
										}
									} else {
										break 'b158;
									}
								}
								v896 = 255u32.min(v598.checked_div(2u32).unwrap_or(0));
								{ let v = splat(v896 as u32); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *mut u32).add(4 * r), v.0[r]); } }
								(v924, v925) = (v9, v668);
								'l170: loop {
									v926 = any(&v924);
									if v926 {
										v928 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(30208)).wrapping_add(0) as *const u32).add(4 * r))));
										v930 = clt_r(v925, v928);
										v931 = and_r(v924, v930);
										v932 = any(&v931);
										if v932 {
											v935 = add_r(v925, splat(1u32 as u32));
											{ let i = words2(v935); stj_u16(v931, splat(0u16 as u32), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v932 {
												v942 = add_r(v925, splat(8u32 as u32));
												(v924, v925) = (v931, v942);
												continue 'l170;
											} else {
												v645 = v666;
												break 'b119;
											}
										} else {
											v645 = v666;
											break 'b119;
										}
									} else {
										v645 = v666;
										break 'b119;
									}
								}
							}
						} else {
							v645 = 0u32;
							break 'b119;
						}
					}
					if v180 {
						'b147: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v147);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v598);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v645);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v191);
							v953 = v115.wrapping_add(12u64);
							if v132 {
								v959 = 0u32;
								break 'b147;
							} else {
								v957 = (((v953 as u64)) as *const u32).read_unaligned();
								v959 = v957;
								break 'b147;
							}
						}
						(((v953 as u64)) as *mut u32).write_unaligned(v959.wrapping_add(v147));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v27.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v592);
						if ((v598 > 0u32)) {
							{ let b = bits(&v179); let xs = words2(splat(1u32 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r | x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words2(splat(v598 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words2(splat(v147 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words2(splat(v592 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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
}

/// `fixupBucketsBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn ib93002ec238a2bca(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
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
	let mut v12: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v90: u32;
	let mut v96: u32;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: u32;
	let mut v132: u64;
	let mut v134: u16;
	let mut v135: u32;
	let mut v137: u16;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v150: R<4>;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v160: i32;
	let mut v161: i32;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: i32;
	let mut v168: i32;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: i32;
	let mut v175: i32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v212: u64;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v234: u32;
	'b5: {
		v1 = k;
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v2 as u64)) as *const u32).read_unaligned();
		v28 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v11 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v11.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v11.wrapping_add((((v12.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
		v63 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v70 = (((v11.wrapping_add((((v12.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v72 = v70.wrapping_mul(v71);
			v76 = v72;
			break 'b12;
		} else {
			v74 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v76 = v74;
			break 'b12;
		}
	}
	v77 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v77 >= v26)) {
		return;
	} else {
		v81 = (v77 as u64);
		v82 = v81.wrapping_mul(28u64);
		v83 = v4.wrapping_add(v82);
		v85 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v85 != 0u32)) {
			return;
		} else {
			v90 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v90 == 0u32)) {
				return;
			} else {
				v96 = (((v7.wrapping_add(v81.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					return;
				} else {
					v102 = (((v3.wrapping_add(v82).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v104 = cge_r(v63, splat(v102 as u32));
					v105 = and_r(v1, v104);
					v106 = bic_r(v1, v105);
					v107 = any(&v106);
					if v107 {
						v109 = v77.wrapping_mul(v30);
						v113 = v8.wrapping_add((((v109.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v114 = (v109 as u64);
						v116 = v9.wrapping_add(v114.wrapping_mul(12u64));
						v120 = v10.wrapping_add((((v109.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v121 = v114.wrapping_mul(2u64);
						v122 = v5.wrapping_add(v121);
						v123 = v6.wrapping_add(v121);
						v124 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v125 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
						v127 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v124, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
						if v107 {
							if ((v64 < v96)) {
								v130 = v64;
								'l27: loop {
									'b30: {
										v132 = ((v130 as u64)).wrapping_mul(2u64);
										v134 = (((v122.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v135 = (v134 as u32);
										v137 = (((v123.wrapping_add(v132) as u64)) as *const u16).read_unaligned();
										v138 = (v137 as u32);
										v140 = ceq_r(v63, splat(0u32 as u32));
										v141 = and_r(v106, v140);
										v142 = any(&v141);
										if v142 {
											v150 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v116.wrapping_add((((v134 as u64)).wrapping_mul(12u64))) as u64); 8], &v141, 12);
											v157 = v116.wrapping_add((((v137 as u64)).wrapping_mul(12u64)));
											v158 = v157.wrapping_add(0u64);
											v159 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v160 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v161 = (((v158 as u64)) as *const i32).read_unaligned();
											(((v158 as u64)) as *mut i32).write_unaligned(v161.wrapping_sub(v160));
											v164 = v157.wrapping_add(4u64);
											v165 = fla((fp as u64).wrapping_add(14852), 12);
											v166 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v167 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v168 = (((v164 as u64)) as *const i32).read_unaligned();
											(((v164 as u64)) as *mut i32).write_unaligned(v168.wrapping_sub(v167));
											v171 = v157.wrapping_add(8u64);
											v172 = fla((fp as u64).wrapping_add(14856), 12);
											v173 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v174 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v141) as u64 * 12)) as *const i32).read_unaligned();
											v175 = (((v171 as u64)) as *const i32).read_unaligned();
											(((v171 as u64)) as *mut i32).write_unaligned(v175.wrapping_sub(v174));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v180 = v135.wrapping_mul(v32);
										v181 = add_r(splat(v180 as u32), v125);
										v185 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v106, v181), 4);
										v188 = ceq_r(and_r(v185, v127), splat(0u32 as u32));
										v189 = and_r(v106, v188);
										v190 = bic_r(v106, v189);
										v191 = bic_r(v190, v105);
										v192 = any(&v191);
										if v192 {
											v194 = fla((fp as u64).wrapping_add(14848), 12);
											v196 = add_r(splat(v135.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v113 as u64)), v196, 12), &v191, 12);
											v201 = fla((fp as u64).wrapping_add(14856), 12);
											v202 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v204 = cne_r(v202, splat((0i64 as i32) as u32));
											v205 = and_r(v191, v204);
											v206 = any(&v205);
											if v206 {
												v212 = v113.wrapping_add((((v138.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v215 = add64(splat64(v212 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(12u64 as u64)));
												v216 = add64(v215, splat64(0u64 as u64));
												v217 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v218 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v218, v217), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v221 = add64(v215, splat64(4u64 as u64));
												v222 = fla((fp as u64).wrapping_add(14852), 12);
												v223 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v224 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v224, v223), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v227 = add64(v215, splat64(8u64 as u64));
												v228 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v229 = ld_u32((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v205, v63), 12);
												stj_u32(v205, sub_r(v229, v228), |j| ((0u64.wrapping_add((v212 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v107 {
										v234 = v130.wrapping_add(v76);
										if v107 {
											if ((v234 < v96)) {
												v130 = v234;
												continue 'l27;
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
			}
		}
	}
}

/// `predictForestKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn ibd091ea70143ed23(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i74b8619c653b1958(cx, st),
		1 => i415f7be615800e29(cx, st),
		_ => 4294967295,
	}
}

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
pub(super) unsafe fn ic009872dbeab6ea3(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i711ca49062fd7b77(cx, st),
		1 => i15e8c3ad46d97d54(cx, st),
		_ => 4294967295,
	}
}

