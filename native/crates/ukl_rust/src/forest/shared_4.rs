//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `copyContinuationBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i77278fb4a2a9edb3(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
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
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v48: u32;
	let mut v53: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v72: u32;
	let mut v75: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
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
					v89 = mul64(cat_w(v87, R([vdupq_n_u32(0); 2])), splat64(2u64 as u64));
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
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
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

/// `rowBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i7bbe3a3a53fc7f0a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v5: R<2>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	'b5: {
		v5 = R([vdupq_n_u32(u32::MAX); 2]);
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 2]);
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
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b16: {
			v63 = bsl_r(v60, { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v65 = mul_r(bsl_r(v60, { let w0 = words2(v56); let w1 = words2(splat(v25 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(8u32 as u32));
			v68 = add64(splat64(v7 as u64), mul64(cat_w(v65, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v70 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v60, v65), 4);
			v72 = ld_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u8, ix_on(v60, v65), 4);
			v74 = clt_r(v63, v72);
			v75 = and_r(v60, v74);
			v76 = any(&v75);
			if v76 {
				v79 = mul_r(splat(32u32 as u32), v63);
				v80 = bsl_r(v75, { let w0 = words2(v79); let w1 = words2(v70); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
				if v76 {
					(v85, v86, v87, v88) = (v75, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v89 = add_r(v80, splat(v86 as u32));
							v90 = cge_r(v89, splat(v21 as u32));
							v91 = mul_r(v89, v70);
							v95 = orr_r(v90, cge_r(v91, add_r(v79, splat(32u32 as u32))));
							v96 = and_r(v85, v95);
							v97 = orr_r(v87, v96);
							v98 = bic_r(v85, v97);
							v99 = bic_r(v98, v59);
							v100 = any(&v99);
							if v100 {
								v104 = v91;
								v106 = sub_r(v104, v79);
								v107 = ie5ffa54ceb0d5d1d(cx, fp.wrapping_add(11264), v99[0], v99[1], v68[0], v68[1], v68[2], v68[3], v89[0], v89[1]);
								v109 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v106.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v110 = bic_r(v99, v109);
								v112 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v107.0[r], vreinterpretq_s32_u32(vandq_u32(v106.0[r], vdupq_n_u32(31))))));
								v118 = bsl_r(v99, orr_r(v88, bsl_r(v110, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v107.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v106).0[r], vdupq_n_u32(31))))))), v112)), v88);
								v121 = v118;
								break 'b22;
							} else {
								v121 = v88;
								break 'b22;
							}
						}
						if v100 {
							v123 = v86.wrapping_add(1u32);
							if v100 {
								if ((v123 < 34u32)) {
									(v85, v86, v87, v88) = (v99, v123, v97, v121);
									continue 'l17;
								} else {
									v83 = v121;
									break 'b16;
								}
							} else {
								v83 = v121;
								break 'b16;
							}
						} else {
							v83 = v121;
							break 'b16;
						}
					}
				} else {
					v83 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v83 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v61 {
			stj_u32(v60, v83, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i7c63d96f3d365202(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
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
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v503: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v229: R<2>;
	let mut v232: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v307: bool;
	let mut v321: bool;
	let mut v309: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: f32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v364: R<2>;
	let mut v369: R<2>;
	let mut v373: R<2>;
	let mut v420: R<2>;
	let mut v375: R<2>;
	let mut v379: R<2>;
	let mut v384: R<2>;
	let mut v389: R<2>;
	let mut v394: R<2>;
	let mut v399: R<2>;
	let mut v404: R<2>;
	let mut v409: R<2>;
	let mut v414: R<2>;
	let mut v418: R<2>;
	let mut v499: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v441: R<4>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v451: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v463: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v472: u32;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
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
		v112 = bsl_r(v19, { let w0 = words2(v111); let w1 = words2(splat(v110 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v113 = bsl_r(v19, { let w0 = words2(v111); let w1 = words2(splat(v110 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = bsl_r(v19, { let w0 = words2(v115); let w1 = words2(splat(v116 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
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
					v140 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(0u64), v119[0], v119[1]);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v147 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(32u64), v119[0], v119[1]);
					v150 = v147;
					break 'b21;
				} else {
					v150 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v154 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(64u64), v119[0], v119[1]);
					v157 = v154;
					break 'b24;
				} else {
					v157 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v161 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(96u64), v119[0], v119[1]);
					v164 = v161;
					break 'b27;
				} else {
					v164 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v168 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(128u64), v119[0], v119[1]);
					v171 = v168;
					break 'b30;
				} else {
					v171 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v175 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(160u64), v119[0], v119[1]);
					v178 = v175;
					break 'b33;
				} else {
					v178 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v182 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(192u64), v119[0], v119[1]);
					v185 = v182;
					break 'b36;
				} else {
					v185 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v189 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(224u64), v119[0], v119[1]);
					v192 = v189;
					break 'b39;
				} else {
					v192 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = orr_r(v143, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v150.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v196 = orr_r(v157, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v198 = orr_r(v171, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v200 = orr_r(v185, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v222 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(256u64), v119[0], v119[1]);
							v225 = v222;
							break 'b45;
						} else {
							v225 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v229 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(288u64), v119[0], v119[1]);
							v232 = v229;
							break 'b51;
						} else {
							v232 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v236 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(320u64), v119[0], v119[1]);
							v239 = v236;
							break 'b57;
						} else {
							v239 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v243 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(352u64), v119[0], v119[1]);
							v246 = v243;
							break 'b65;
						} else {
							v246 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v250 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(384u64), v119[0], v119[1]);
							v253 = v250;
							break 'b74;
						} else {
							v253 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v257 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(416u64), v119[0], v119[1]);
							v260 = v257;
							break 'b82;
						} else {
							v260 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v264 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(448u64), v119[0], v119[1]);
							v267 = v264;
							break 'b88;
						} else {
							v267 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v271 = i18fff52e53cd0d72(cx, fp.wrapping_add(27648), v128[0], v128[1], v21.wrapping_add(480u64), v119[0], v119[1]);
							v274 = v271;
							break 'b93;
						} else {
							v274 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v276 = orr_r(v225, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v278 = orr_r(v239, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v246.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v280 = orr_r(v253, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v282 = orr_r(v267, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v274.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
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
						v298 = mul64(cat_w(v285, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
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
											v326 = bsl_r(v304, R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v321 { u32::MAX } else { 0 }));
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
											v336 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v306.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32)))));
											v340 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v331, v336), 4);
											v341 = add_r(v336, splat(1u32 as u32));
											v345 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v331, v341), 4);
											v346 = and_r(v340, splat(65535u32 as u32));
											v347 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v340.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v131 {
												v350 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v354 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v350, splat(0u32 as u32)), splat(1))), v194);
												v359 = orr_r(v354, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v350, splat(1u32 as u32)), splat(1))), v196));
												v364 = orr_r(v359, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v350, splat(2u32 as u32)), splat(1))), v198));
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v350, splat(3u32 as u32)), splat(1))), v200));
												v373 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v369.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v420 = v373;
												break 'b81;
											} else {
												v375 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v379 = and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v375, splat(0u32 as u32)), splat(1))), v194);
												v384 = orr_r(v379, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v375, splat(1u32 as u32)), splat(1))), v196));
												v389 = orr_r(v384, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v375, splat(2u32 as u32)), splat(1))), v198));
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v375, splat(3u32 as u32)), splat(1))), v200));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v375, splat(4u32 as u32)), splat(1))), v206));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v375, splat(5u32 as u32)), splat(1))), v207));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v375, splat(6u32 as u32)), splat(1))), v208));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 2]), and_r(ceq_r(v375, splat(7u32 as u32)), splat(1))), v209));
												v418 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v414.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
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
											v432 = cne_r(orr_r(v425, and_r(v428, and_r(v427, splat(1)))), R([vdupq_n_u32(0); 2]));
											v434 = ceq_r(v347, splat(2u32 as u32));
											v435 = and_r(v331, v434);
											v436 = any(&v435);
											if v436 {
												v441 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v345, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v443 = and_r(v420, splat(0xffff));
												v444 = clt_r(v443, splat(512u32 as u32));
												v445 = v444;
												v446 = and_r(v435, v445);
												v451 = lda_u32(add64(v441, mul64(cat_w(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v443.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v446);
												v457 = bsl_r(v435, and_r(v444, cne_r(and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v451.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v443, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v432);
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
								v312 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v310.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v313 = and_r(v293, v312);
								v314 = f32::from_bits(2143289344u32 as u32);
								v315 = bsl_r(v313, splat(v314.to_bits()), v287);
								v316 = bsl_r(v313, splat(v314.to_bits()), v288);
								v317 = orr_r(v286, v313);
								v318 = bic_r(v293, v317);
								v319 = any(&v318);
								if v319 {
									v477 = sub_r(R([vdupq_n_u32(0); 2]), add_r(v310, splat((1i64 as i32) as u32)));
									v479 = ld_u32((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v318, v285), 4);
									v480 = mul_r(splat(2u32 as u32), v477);
									v484 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v318, v480), 4);
									v485 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v479.0[r], v484.0[r], v316.0[r])));
									v486 = bsl_r(v318, v485, v316);
									v487 = add_r(v480, splat(1u32 as u32));
									v491 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v318, v487), 4);
									v492 = R(core::array::from_fn::<_, 2, _>(|r| vfmaq_f32_bits(v479.0[r], v491.0[r], v315.0[r])));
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
	(st.add(16) as *mut R<2>).write_unaligned(v19);
	(st.add(48) as *mut u32).write_unaligned(v73);
	(st.add(64) as *mut u32).write_unaligned(v110);
	(st.add(80) as *mut R<2>).write_unaligned(v112);
	(st.add(112) as *mut R<2>).write_unaligned(v113);
	(st.add(144) as *mut R<2>).write_unaligned(v121);
	(st.add(176) as *mut R<2>).write_unaligned(v126);
	(st.add(208) as *mut R<2>).write_unaligned(v128);
	(st.add(240) as *mut bool).write_unaligned(v129);
	(st.add(256) as *mut R<2>).write_unaligned(v135);
	(st.add(288) as *mut R<2>).write_unaligned(v136);
	return 1;
}

/// `packBucketsKernel`'s chunk of every lane.
pub(super) unsafe fn i8723d27b80a1bc4b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v3: R<2>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v77: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	'b5: {
		v3 = R([vdupq_n_u32(u32::MAX); 2]);
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 2]);
		v15 = (((v4 as u64)) as *const u32).read_unaligned();
		v17 = (((v4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v4.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v22 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v26 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v26)) {
				return;
			} else {
				v31 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v36 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v31 >= v36)) {
					return;
				} else {
					v40 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v45 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v40 >= v45)) {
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
	v50 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v52 = cge_r(v50, splat(v19 as u32));
	v53 = bic_r(v3, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = mul_r(splat(32u32 as u32), v50);
			v57 = bsl_r(v53, { let w0 = words2(v56); let w1 = words2(splat(v17 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			if v54 {
				(v60, v61, v62, v63) = (v53, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v64 = add_r(v57, splat(v61 as u32));
						v65 = cge_r(v64, splat(v15 as u32));
						v66 = mul_r(v64, splat(v17 as u32));
						v70 = orr_r(v65, cge_r(v66, add_r(v56, splat(32u32 as u32))));
						v71 = and_r(v60, v70);
						v72 = orr_r(v62, v71);
						v73 = bic_r(v60, v72);
						v74 = bic_r(v73, v52);
						v75 = any(&v74);
						if v75 {
							v81 = v66;
							v83 = sub_r(v81, v56);
							v87 = ld_u32((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v74, v64), 4);
							v89 = R(core::array::from_fn::<_, 2, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v90 = bic_r(v74, v89);
							v92 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v87.0[r], vreinterpretq_s32_u32(vandq_u32(v83.0[r], vdupq_n_u32(31))))));
							v98 = bsl_r(v74, orr_r(v63, bsl_r(v90, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v87.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 2]), v83).0[r], vdupq_n_u32(31))))))), v92)), v63);
							v101 = v98;
							break 'b20;
						} else {
							v101 = v63;
							break 'b20;
						}
					}
					if v75 {
						v103 = v61.wrapping_add(1u32);
						if v75 {
							if ((v103 < 34u32)) {
								(v60, v61, v62, v63) = (v74, v103, v72, v101);
								continue 'l14;
							} else {
								v77 = v101;
								break 'b15;
							}
						} else {
							v77 = v101;
							break 'b15;
						}
					} else {
						v77 = v101;
						break 'b15;
					}
				}
			} else {
				v77 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v54 {
			stj_u32(v53, v77, |j| ((0u64.wrapping_add((v6 as u64))).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 4)) as *mut u8);
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `decompressRowsKernel`'s chunk of some lanes.
pub(super) unsafe fn i8d6c452c5495a322(cx: Cx, k: R<2>) {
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
								v237 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v136, v196), 4);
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
						v244 = ld_u32((0u64.wrapping_add((v11 as u64))) as *const u8, ix_on(v136, v224), 4);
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
				{ let i = words2(v251); stj_u32(v136, v256, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v258); stj_u32(v136, R(core::array::from_fn::<_, 2, _>(|r| vfmulq_f32_bits(v225.0[r], v250.0[r]))), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i8f696c98ad5d2d70(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v79: u64;
	let mut v58: R<2>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v164: u64;
	let mut v165: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v1 = (st.add(16) as *const R<2>).read_unaligned();
	v79 = (st.add(48) as *const u64).read_unaligned();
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

/// `clearBucketsBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn i9511bfca673a832d(cx: Cx, k: R<2>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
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
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u32;
	let mut v98: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v151: u32;
	let mut v155: u16;
	let mut v156: u32;
	let mut v157: bool;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v173: u64;
	let mut v180: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v188: bool;
	let mut v161: bool;
	let mut v193: u64;
	let mut v251: u32;
	let mut v196: u32;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v205: u32;
	let mut v218: u32;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v235: u32;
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
		v26 = (((v1 as u64)) as *const u32).read_unaligned();
		v28 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v10 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
		v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v64 = iota(cx.lid0);
		v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v71 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v72 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v73 = v71.wrapping_mul(v72);
			v77 = v73;
			break 'b12;
		} else {
			v75 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v77 = v75;
			break 'b12;
		}
	}
	v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v78 >= v26)) {
		return;
	} else {
		v82 = (v78 as u64);
		v83 = v82.wrapping_mul(28u64);
		v84 = v3.wrapping_add(v83);
		v86 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v86 != 0u32)) {
			return;
		} else {
			v91 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v91 == 0u32)) {
				return;
			} else {
				if ((v63 >= v32)) {
					return;
				} else {
					'b23: {
						v98 = (v65 == 0u32);
						if v98 {
							v100 = (v63 == 0u32);
							v103 = v100;
							break 'b23;
						} else {
							v103 = v98;
							break 'b23;
						}
					}
					'b26: {
						if v103 {
							v105 = ceq_r(v64, splat(0u32 as u32));
							v108 = v105;
							break 'b26;
						} else {
							v108 = splat(if v103 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b29: {
						v109 = v108;
						v110 = and_r(v0, v109);
						v111 = any(&v110);
						if v111 {
							(((v9.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v120 = (((v5.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
					if ((v120 == 0u32)) {
						return;
					} else {
						v126 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v127 = (fp as u64).wrapping_add(13312);
						core::ptr::write_bytes((v127 as u64) as *mut u8, 0, 12);
						core::ptr::write_bytes((v127 as u64) as *mut u8, 0, 8);
						(((v127 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v131 = (fp as u64).wrapping_add(13316);
						(((v131 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v133 = (fp as u64).wrapping_add(13320);
						(((v133 as u64)) as *mut i32).write_unaligned((0i64 as i32));
						v135 = v78.wrapping_mul(v30);
						v139 = v6.wrapping_add((((v135.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v140 = (v135 as u64);
						v142 = v7.wrapping_add(v140.wrapping_mul(12u64));
						v146 = v8.wrapping_add((((v135.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v148 = v4.wrapping_add(v140.wrapping_mul(2u64));
						if ((v65 < v120)) {
							v151 = v65;
							'l34: loop {
								'b37: {
									v155 = (((v148.wrapping_add((((v151 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
									v156 = (v155 as u32);
									v157 = (v63 == 0u32);
									if v157 {
										v163 = ceq_r(v64, splat(0u32 as u32));
										v166 = v163;
										break 'b37;
									} else {
										v166 = splat(if v157 { u32::MAX } else { 0 });
										break 'b37;
									}
								}
								'b40: {
									v167 = v166;
									v168 = and_r(v0, v167);
									v169 = any(&v168);
									if v169 {
										v173 = v142.wrapping_add((((v155 as u64)).wrapping_mul(12u64)));
										core::ptr::copy((v127 as u64) as *const u8, (v173 as u64) as *mut u8, 12);
										break 'b40;
									} else {
										break 'b40;
									}
								}
								'b43: {
									v180 = v146.wrapping_add((((v156.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
									v183 = v180.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
									v184 = (((v183 as u64)) as *const u32).read_unaligned();
									if ((v184 == 0u32)) {
										break 'b43;
									} else {
										v188 = any(&v0);
										if v188 {
											'b54: {
												v193 = v139.wrapping_add((((v156.wrapping_mul(v126) as u64)).wrapping_mul(12u64)));
												if v188 {
													if ((v184 != 0u32)) {
														v196 = v184;
														'l57: loop {
															'b63: {
																v199 = (((v196 & 0u32.wrapping_sub(v196))).leading_zeros() as u32);
																v200 = 31u32.wrapping_sub(v199);
																v202 = (v196 & v196.wrapping_sub(1u32));
																v205 = v63.wrapping_mul(32u32).wrapping_add(v200).wrapping_mul(32u32);
																if v188 {
																	v218 = 0u32;
																	'l62: loop {
																		'b68: {
																			v220 = add_r(splat(v205.wrapping_add(v218) as u32), v64);
																			v222 = clt_r(v220, splat(v126 as u32));
																			v223 = and_r(v0, v222);
																			v224 = any(&v223);
																			if v224 {
																				cpy(at(0u64.wrapping_add((v193 as u64)), v220, 12), [(v127 as u64); 8], &v223, 12);
																				break 'b68;
																			} else {
																				break 'b68;
																			}
																		}
																		if v188 {
																			v235 = v218.wrapping_add(8u32);
																			if v188 {
																				if ((v235 < 32u32)) {
																					v218 = v235;
																					continue 'l62;
																				} else {
																					break 'b63;
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																} else {
																	break 'b63;
																}
															}
															if v188 {
																if ((v202 != 0u32)) {
																	v196 = v202;
																	continue 'l57;
																} else {
																	break 'b54;
																}
															} else {
																break 'b54;
															}
														}
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											}
											v208 = ceq_r(v64, splat(0u32 as u32));
											v209 = and_r(v0, v208);
											v210 = any(&v209);
											if v210 {
												(((v183 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b43;
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								}
								v161 = any(&v0);
								if v161 {
									v251 = v151.wrapping_add(v77);
									if v161 {
										if ((v251 < v120)) {
											v151 = v251;
											continue 'l34;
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
					}
				}
			}
		}
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(514, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i9741b3fd49ad17a5(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v19: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v557: R<2>;
	let mut v562: R<2>;
	let mut v542: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v573: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 2]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(320) as *const u32).read_unaligned();
	v110 = (st.add(336) as *const u32).read_unaligned();
	v112 = (st.add(352) as *const R<2>).read_unaligned();
	v113 = (st.add(384) as *const R<2>).read_unaligned();
	v121 = (st.add(416) as *const R<2>).read_unaligned();
	v126 = (st.add(448) as *const R<2>).read_unaligned();
	v127 = (st.add(480) as *const R<2>).read_unaligned();
	v128 = (st.add(512) as *const bool).read_unaligned();
	v134 = (st.add(528) as *const R<2>).read_unaligned();
	v135 = (st.add(560) as *const R<2>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v523 = mul_r(splat(2u32 as u32), v121);
			{ let i = words2(v523); stj_u32(v127, v134, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v528 = add_r(v523, splat(1u32 as u32));
			{ let i = words2(v528); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							v547 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v538.0[r], v546.0[r])));
							v548 = add_r(v542, splat(1u32 as u32));
							v552 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v520, v548), 4);
							v553 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v539.0[r], v552.0[r])));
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
			{ let i = words2(v557); stj_u32(v520, v555, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v562 = add_r(v557, splat(1u32 as u32));
			{ let i = words2(v562); stj_u32(v520, v556, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(515, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
pub(super) unsafe fn i99ab5d9d8c199971(cx: Cx, k: R<2>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<2>;
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v525: R<2>;
	let mut v530: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v539: u32;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v559: R<2>;
	let mut v564: R<2>;
	let mut v544: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v575: u32;
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v19 = (st.add(16) as *const R<2>).read_unaligned();
	v73 = (st.add(48) as *const u32).read_unaligned();
	v110 = (st.add(64) as *const u32).read_unaligned();
	v112 = (st.add(80) as *const R<2>).read_unaligned();
	v113 = (st.add(112) as *const R<2>).read_unaligned();
	v121 = (st.add(144) as *const R<2>).read_unaligned();
	v126 = (st.add(176) as *const R<2>).read_unaligned();
	v128 = (st.add(208) as *const R<2>).read_unaligned();
	v129 = (st.add(240) as *const bool).read_unaligned();
	v135 = (st.add(256) as *const R<2>).read_unaligned();
	v136 = (st.add(288) as *const R<2>).read_unaligned();
	if ((v73 == 1u32)) {
		if v129 {
			v525 = mul_r(splat(2u32 as u32), v121);
			{ let i = words2(v525); stj_u32(v128, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v530 = add_r(v525, splat(1u32 as u32));
			{ let i = words2(v530); stj_u32(v128, v136, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v521 = and_r(v126, ceq_r(v113, splat(0u32 as u32)));
		v522 = and_r(v19, v521);
		v523 = any(&v522);
		if v523 {
			'b11: {
				if v523 {
					if ((0u32 < v73)) {
						(v539, v540, v541) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v544 = mul_r(splat(2u32 as u32), add_r(splat(v539.wrapping_mul(v110) as u32), v112));
							v548 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v522, v544), 4);
							v549 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v540.0[r], v548.0[r])));
							v550 = add_r(v544, splat(1u32 as u32));
							v554 = ld_u32((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v522, v550), 4);
							v555 = R(core::array::from_fn::<_, 2, _>(|r| vfaddq_f32_bits(v541.0[r], v554.0[r])));
							if v523 {
								v575 = v539.wrapping_add(1u32);
								if v523 {
									if ((v575 < v73)) {
										(v539, v540, v541) = (v575, v549, v555);
										continue 'l12;
									} else {
										(v557, v558) = (v549, v555);
										break 'b11;
									}
								} else {
									(v557, v558) = (v549, v555);
									break 'b11;
								}
							} else {
								(v557, v558) = (v549, v555);
								break 'b11;
							}
						}
					} else {
						(v557, v558) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v557, v558) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v559 = mul_r(splat(2u32 as u32), v121);
			{ let i = words2(v559); stj_u32(v522, v557, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v564 = add_r(v559, splat(1u32 as u32));
			{ let i = words2(v564); stj_u32(v522, v558, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `clearBucketsBatchKernel`'s chunk of every lane.
pub(super) unsafe fn ia63a6b3e8cc77182(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<2>;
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
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u32;
	let mut v98: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v353: u64;
	let mut v357: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v246: u64;
	let mut v248: u64;
	let mut v250: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v121: u32;
	let mut v266: u32;
	let mut v127: u32;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v270: u16;
	let mut v271: u32;
	let mut v272: bool;
	let mut v152: u32;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v156: u16;
	let mut v157: u32;
	let mut v158: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v288: u64;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v295: u64;
	let mut v298: u64;
	let mut v299: u32;
	let mut v174: u64;
	let mut v306: u64;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v276: u32;
	let mut v309: u32;
	let mut v192: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v326: u32;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v162: u32;
	let mut v195: u32;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v198: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v212: u32;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v339: u32;
	let mut v225: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v26 = (((v1 as u64)) as *const u32).read_unaligned();
		v28 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v10 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
		v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v64 = iota(cx.lid0);
		v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v71 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v72 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v73 = v71.wrapping_mul(v72);
			v77 = v73;
			break 'b12;
		} else {
			v75 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v77 = v75;
			break 'b12;
		}
	}
	v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v78 >= v26)) {
		return;
	} else {
		v82 = (v78 as u64);
		v83 = v82.wrapping_mul(28u64);
		v84 = v3.wrapping_add(v83);
		v86 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v86 != 0u32)) {
			return;
		} else {
			v91 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v91 == 0u32)) {
				return;
			} else {
				if ((v63 >= v32)) {
					return;
				} else {
					'b23: {
						v98 = (v65 == 0u32);
						if v98 {
							v100 = (v63 == 0u32);
							v103 = v100;
							break 'b23;
						} else {
							v103 = v98;
							break 'b23;
						}
					}
					'b26: {
						if v103 {
							v105 = ceq_r(v64, splat(0u32 as u32));
							v108 = v105;
							break 'b26;
						} else {
							v108 = splat(if v103 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					v109 = v108;
					v110 = any(&v109);
					v111 = bic_r(v0, v109);
					v112 = any(&v111);
					if v112 {
						'b33: {
							if v110 {
								(((v9.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v121 = (((v5.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							return;
						} else {
							v127 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v128 = (fp as u64).wrapping_add(13312);
							core::ptr::write_bytes((v128 as u64) as *mut u8, 0, 12);
							core::ptr::write_bytes((v128 as u64) as *mut u8, 0, 8);
							(((v128 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v132 = (fp as u64).wrapping_add(13316);
							(((v132 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v134 = (fp as u64).wrapping_add(13320);
							(((v134 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v136 = v78.wrapping_mul(v30);
							v140 = v6.wrapping_add((((v136.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
							v141 = (v136 as u64);
							v143 = v7.wrapping_add(v141.wrapping_mul(12u64));
							v147 = v8.wrapping_add((((v136.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
							v149 = v4.wrapping_add(v141.wrapping_mul(2u64));
							if ((v65 < v121)) {
								v152 = v65;
								'l43: loop {
									'b49: {
										v156 = (((v149.wrapping_add((((v152 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
										v157 = (v156 as u32);
										v158 = (v63 == 0u32);
										if v158 {
											v165 = ceq_r(v64, splat(0u32 as u32));
											v168 = v165;
											break 'b49;
										} else {
											v168 = splat(if v158 { u32::MAX } else { 0 });
											break 'b49;
										}
									}
									'b55: {
										v169 = v168;
										v170 = any(&v169);
										if v170 {
											v174 = v143.wrapping_add((((v156 as u64)).wrapping_mul(12u64)));
											core::ptr::copy((v128 as u64) as *const u8, (v174 as u64) as *mut u8, 12);
											break 'b55;
										} else {
											break 'b55;
										}
									}
									'b65: {
										v181 = v147.wrapping_add((((v157.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
										v184 = v181.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
										v185 = (((v184 as u64)) as *const u32).read_unaligned();
										if ((v185 == 0u32)) {
											break 'b65;
										} else {
											'b74: {
												v192 = v140.wrapping_add((((v157.wrapping_mul(v127) as u64)).wrapping_mul(12u64)));
												if ((v185 != 0u32)) {
													v195 = v185;
													'l73: loop {
														v198 = (((v195 & 0u32.wrapping_sub(v195))).leading_zeros() as u32);
														v199 = 31u32.wrapping_sub(v198);
														v201 = (v195 & v195.wrapping_sub(1u32));
														v204 = v63.wrapping_mul(32u32).wrapping_add(v199).wrapping_mul(32u32);
														v212 = 0u32;
														'l77: loop {
															'b85: {
																v214 = add_r(splat(v204.wrapping_add(v212) as u32), v64);
																v216 = clt_r(v214, splat(v127 as u32));
																v217 = any(&v216);
																if v217 {
																	cpy(at(0u64.wrapping_add((v192 as u64)), v214, 12), [(v128 as u64); 8], &v216, 12);
																	break 'b85;
																} else {
																	break 'b85;
																}
															}
															v225 = v212.wrapping_add(8u32);
															if ((v225 < 32u32)) {
																v212 = v225;
																continue 'l77;
															} else {
																if ((v201 != 0u32)) {
																	v195 = v201;
																	continue 'l73;
																} else {
																	break 'b74;
																}
															}
														}
													}
												} else {
													break 'b74;
												}
											}
											v207 = ceq_r(v64, splat(0u32 as u32));
											v208 = any(&v207);
											if v208 {
												(((v184 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b65;
											} else {
												break 'b65;
											}
										}
									}
									v162 = v152.wrapping_add(v77);
									if ((v162 < v121)) {
										v152 = v162;
										continue 'l43;
									} else {
										return;
									}
								}
							} else {
								return;
							}
						}
					} else {
						v353 = v82.wrapping_mul(4u64);
						(((v9.wrapping_add(v353) as u64)) as *mut u32).write_unaligned(0u32);
						v357 = (((v5.wrapping_add(v353) as u64)) as *const u32).read_unaligned();
						if ((v357 == 0u32)) {
							return;
						} else {
							v241 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = (fp as u64).wrapping_add(13312);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 12);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 8);
							(((v242 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v246 = (fp as u64).wrapping_add(13316);
							(((v246 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v248 = (fp as u64).wrapping_add(13320);
							(((v248 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v250 = v78.wrapping_mul(v30);
							v254 = v6.wrapping_add((((v250.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
							v255 = (v250 as u64);
							v257 = v7.wrapping_add(v255.wrapping_mul(12u64));
							v261 = v8.wrapping_add((((v250.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
							v263 = v4.wrapping_add(v255.wrapping_mul(2u64));
							if ((v65 < v357)) {
								v266 = v65;
								'l38: loop {
									'b44: {
										v270 = (((v263.wrapping_add((((v266 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
										v271 = (v270 as u32);
										v272 = (v63 == 0u32);
										if v272 {
											v279 = ceq_r(v64, splat(0u32 as u32));
											v282 = v279;
											break 'b44;
										} else {
											v282 = splat(if v272 { u32::MAX } else { 0 });
											break 'b44;
										}
									}
									'b50: {
										v283 = v282;
										v284 = any(&v283);
										if v284 {
											v288 = v257.wrapping_add((((v270 as u64)).wrapping_mul(12u64)));
											core::ptr::copy((v242 as u64) as *const u8, (v288 as u64) as *mut u8, 12);
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b56: {
										v295 = v261.wrapping_add((((v271.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
										v298 = v295.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
										v299 = (((v298 as u64)) as *const u32).read_unaligned();
										if ((v299 == 0u32)) {
											break 'b56;
										} else {
											'b64: {
												v306 = v254.wrapping_add((((v271.wrapping_mul(v241) as u64)).wrapping_mul(12u64)));
												if ((v299 != 0u32)) {
													v309 = v299;
													'l63: loop {
														v312 = (((v309 & 0u32.wrapping_sub(v309))).leading_zeros() as u32);
														v313 = 31u32.wrapping_sub(v312);
														v315 = (v309 & v309.wrapping_sub(1u32));
														v318 = v63.wrapping_mul(32u32).wrapping_add(v313).wrapping_mul(32u32);
														v326 = 0u32;
														'l68: loop {
															'b80: {
																v328 = add_r(splat(v318.wrapping_add(v326) as u32), v64);
																v330 = clt_r(v328, splat(v241 as u32));
																v331 = any(&v330);
																if v331 {
																	cpy(at(0u64.wrapping_add((v306 as u64)), v328, 12), [(v242 as u64); 8], &v330, 12);
																	break 'b80;
																} else {
																	break 'b80;
																}
															}
															v339 = v326.wrapping_add(8u32);
															if ((v339 < 32u32)) {
																v326 = v339;
																continue 'l68;
															} else {
																if ((v315 != 0u32)) {
																	v309 = v315;
																	continue 'l63;
																} else {
																	break 'b64;
																}
															}
														}
													}
												} else {
													break 'b64;
												}
											}
											v321 = ceq_r(v64, splat(0u32 as u32));
											v322 = any(&v321);
											if v322 {
												(((v298 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b56;
											} else {
												break 'b56;
											}
										}
									}
									v276 = v266.wrapping_add(v77);
									if ((v276 < v357)) {
										v266 = v276;
										continue 'l38;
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
		}
	}
}

/// `countFlatTreesBatchKernel`'s chunk of some lanes.
pub(super) unsafe fn ia7c15f51825b1814(cx: Cx, k: R<2>) {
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

