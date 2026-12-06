//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_px_code`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27ac92e985202ef3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = i0c8e23a0641fea0e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = i2202bf09c9b36511(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27afbbdd299cd232(cx: Cx) {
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
	ie4b318ec51c0348d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27caa8ef4f6d86dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v176: R<1>;
	let mut v182: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v241: R<2>;
	let mut v243: u64;
	let mut v280: u32;
	let mut v282: R<2>;
	let mut v287: R<2>;
	let mut v288: i32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: u64;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: u64;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: u32;
	let mut v336: R<2>;
	let mut v339: u64;
	let mut v340: u32;
	let mut v341: u32;
	let mut v343: u64;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<1>;
	v8 = k;
	v60 = (cx.fp as u64).wrapping_add(7936);
	v61 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = i7ba4b6e0ce22ac45(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, a27);
	v68 = ceq_r(v66, splat(4294967295u32 as u32));
	v69 = and_r(v8, v68);
	v70 = bic_r(v8, v69);
	v71 = any(&v70);
	if v71 {
		'b5: {
			v73 = (words1(v66)[first(&v70) & 15] as u32);
			v74 = if1262ca77a0d9f08(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v70, a5, a3, v73);
			v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v70);
			v77 = mul_r(v66, v76);
			v80 = add64(splat64(a1 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v82 = lda_u32(add64(a3, splat64(16u64 as u64)), v70);
			v83 = mul_r(v66, v82);
			v85 = add64(splat64(a2 as u64), cat_w(v83, R([vdupq_n_u32(0); 1])));
			v89 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v91 = mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v92 = add64(splat64(a4 as u64), v91);
			v93 = add64(splat64(a5 as u64), v91);
			v96 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(16u32 as u32)), a28);
			v97 = lda_u32(a3, v70);
			v102 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
			v103 = cge_r(v96, v102);
			v104 = v103;
			v105 = bic_r(v70, v104);
			v106 = any(&v105);
			if v106 {
				v110 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v105, v89), 4);
				v111 = cne_r(v110, splat(0u32 as u32));
				v112 = v111;
				v113 = bic_r(v105, v112);
				v115 = ld_u32(base_on(&v113, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v113, v89), 4);
				v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
				v121 = v118;
				break 'b5;
			} else {
				v121 = v103;
				break 'b5;
			}
		}
		v122 = v121;
		v123 = and_r(v70, v122);
		v124 = orr_r(v69, v123);
		v125 = bic_r(v70, v124);
		v126 = any(&v125);
		if v126 {
			v129 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v125, v77), 4);
			v130 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v60, v129);
			v132 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v125, v77), 4);
			v133 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v60, v132);
			v135 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v125, v83), 1);
			v137 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v125, v83), 1);
			v138 = (words1(v135)[first(&v125) & 15] as u32);
			v139 = (words1(v137)[first(&v125) & 15] as u32);
			v140 = i329e58e02a050a24(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v130, v133, v96, v138, v139);
			v141 = mul_r(splat(8u32 as u32), v96);
			v147 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v125);
			v148 = ceq_r(v140, splat(4294967295u32 as u32));
			v151 = orr_r(v148, ceq_r(v147, splat(268435455u32 as u32)));
			v152 = and_r(v125, v151);
			v153 = orr_r(v124, v152);
			v154 = bic_r(v125, v153);
			v155 = any(&v154);
			if v155 {
				v162 = add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
				v163 = lda_u32(v162, v154);
				v169 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v170 = mul_r(splat(8u32 as u32), v169);
				v176 = lda_u32(add64(v130, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v170, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v182 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v188 = lda_u32(add64(v130, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v170, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v189 = cne_r(v163, splat(6u32 as u32));
				v190 = ceq_r(v163, splat(6u32 as u32));
				v191 = ceq_r(v163, splat(7u32 as u32));
				v192 = orr_r(v190, v191);
				v193 = v191;
				v194 = and_r(v154, v193);
				v195 = bic_r(v154, v193);
				v201 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v194);
				v202 = bsl_r(v195, v147, v201);
				v204 = ceq_r(v202, splat(268435455u32 as u32));
				v205 = and_r(v154, v204);
				v206 = orr_r(v153, v205);
				v207 = bic_r(v154, v206);
				v208 = any(&v207);
				if v208 {
					v215 = lda_u32(add64(v80, mul64(cat_w(add_r(splat(2u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v207);
					v216 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v207, v60, v215);
					(v219, v220) = (v207, 0u32);
					'l12: loop {
						'b17: {
							v221 = any(&v219);
							if v221 {
								v228 = clt_r(splat(v220 as u32), v188);
								v229 = and_r(v219, v228);
								v230 = any(&v229);
								if v230 {
									'b22: {
										v233 = idc32a63bafe44b84(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v229, v60, v176, v182, v220);
										v234 = v220.wrapping_add(1u32);
										v236 = clt_r(splat(v234 as u32), v188);
										v237 = and_r(v229, v236);
										v238 = any(&v237);
										if v238 {
											v241 = fla((cx.fp as u64).wrapping_add(23808), 128);
											v243 = ((v220 as u64)).wrapping_mul(8u64);
											{ let i = words1(iota(0)); stj_u64(v237, v233, |j| (((cx.fp as u64).wrapping_add(23808).wrapping_add((v243 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
											break 'b22;
										} else {
											break 'b22;
										}
									}
									'b28: {
										v248 = v189;
										v249 = and_r(v229, v248);
										v250 = any(&v249);
										if v250 {
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v249, v216, v147, splat(v220 as u32), v233);
											break 'b28;
										} else {
											break 'b28;
										}
									}
									'b34: {
										v255 = v192;
										v256 = and_r(v229, v255);
										v257 = any(&v256);
										if v257 {
											v260 = ceq_r(splat(v234 as u32), v188);
											v261 = and_r(v256, v260);
											v262 = bic_r(v256, v260);
											v268 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v261);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v256, v216, v202, splat(v220 as u32), bsl_w(v262, v233, cat_w(sub_r(splat(4294967295u32 as u32), v268), R([vdupq_n_u32(0); 1]))));
											break 'b34;
										} else {
											break 'b34;
										}
									}
									v275 = bic_r(v229, v206);
									v276 = any(&v275);
									if v276 {
										(v219, v220) = (v275, v234);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						'b23: {
							v223 = v189;
							v224 = and_r(v207, v223);
							v225 = any(&v224);
							if v225 {
								v280 = ((-1i64 as i32) as u32);
								v282 = lda_u64(add64(v216, splat64(600u64 as u64)), v224);
								v287 = add64(v216, add64(v282, cat_w(mul_r(splat(4u32 as u32), v147), R([vdupq_n_u32(0); 1]))));
								v288 = (v280 as i32);
								sta_u32(v287, v224, splat(v288 as u32));
								i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v224, v216, v147, splat(v288 as u32));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						'b29: {
							v293 = v192;
							v294 = and_r(v207, v293);
							v295 = any(&v294);
							if v295 {
								v298 = lda_u64(add64(v216, splat64(600u64 as u64)), v294);
								sta_u32(add64(v216, add64(v298, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 1])))), v294, splat((1i64 as i32) as u32));
								i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v294, v216, v202, splat((1i64 as i32) as u32));
								break 'b29;
							} else {
								break 'b29;
							}
						}
						v309 = cne_r(v137, splat(4u32 as u32));
						v310 = and_r(v207, v309);
						v311 = orr_r(v206, v310);
						v312 = bic_r(v207, v311);
						v313 = any(&v312);
						if v313 {
							'b39: {
								v315 = fla((cx.fp as u64).wrapping_add(27904), 56);
								v316 = add64(v80, splat64(40u64 as u64));
								v317 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v312, v77), 4);
								v318 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v60, v317);
								v319 = fla((cx.fp as u64).wrapping_add(29696), 56);
								v320 = (l64(v133)[first(&v312) & 15] as u64);
								v322 = eq64(v133, splat64(v320 as u64));
								v323 = bic_r(v312, v322);
								v324 = (l64(v318)[first(&v312) & 15] as u64);
								v326 = eq64(v318, splat64(v324 as u64));
								v327 = bic_r(v312, v326);
								v328 = orr_r(v323, v327);
								v329 = any(&v328);
								if v329 {
									v332 = (l64(v80)[first(&v312) & 15] as u64);
									v333 = (words1(v135)[first(&v312) & 15] as u32);
									v334 = (words1(v137)[first(&v312) & 15] as u32);
									i0c55db8ec0da99a8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v332, v133, v318, 2u32, v333, v334, splat64(0u64 as u64));
									v336 = fla((cx.fp as u64).wrapping_add(35840), 56);
									cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(35840), &v312, 56);
									break 'b39;
								} else {
									v339 = (l64(v80)[first(&v312) & 15] as u64);
									v340 = (words1(v135)[first(&v312) & 15] as u32);
									v341 = (words1(v137)[first(&v312) & 15] as u32);
									idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v339, v320, v324, 2u32, v340, v341, 0u64);
									v343 = (cx.fp as u64).wrapping_add(35840);
									cpy(at((cx.fp as u64).wrapping_add(29696), iota(0), 56), [(v343 as u64); 16], &v312, 56);
									break 'b39;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(29696), &v312, 56);
							v347 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v312, v77), 4);
							v348 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v60, v347);
							v349 = fla((cx.fp as u64).wrapping_add(23808), 128);
							v350 = sub_r(v188, splat(1u32 as u32));
							v351 = R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i3cd3db4692e65c6e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, splat64(v60 as u64), v130, v315, v348, v140, v349, v350, splat(if true { u32::MAX } else { 0 }), orr_r(v351, add_r(v202, splat(1u32 as u32))));
							v355 = bic_r(v312, v293);
							sta_u32(v162, v312, bsl_r(v355, splat(3u32 as u32), splat(4u32 as u32)));
							v358 = and_r(v312, v293);
							v359 = any(&v358);
							if v359 {
								v361 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v358, v77), 4);
								v362 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v358, v60, v361);
								v364 = lda_u32(add64(v133, splat64(360u64 as u64)), v358);
								i839150ee747cbbc7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v358, v362, v364, v140, v216, v202);
								return ;
							} else {
								return ;
							}
						} else {
							return ;
						}
					}
				} else {
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27def2c25b630be3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v41: R<1>;
	let mut v94: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v128: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v156: R<1>;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v157: R<1>;
	let mut v159: u64;
	let mut v160: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v231: u32;
	let mut v232: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v259: u32;
	let mut v260: u64;
	let mut v263: u32;
	let mut v264: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v287: u32;
	let mut v288: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u64;
	let mut v304: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u64;
	let mut v358: u32;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v398: u32;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v414: u32;
	let mut v415: u64;
	let mut v418: u32;
	let mut v419: u64;
	let mut v422: u32;
	let mut v423: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v434: u32;
	let mut v435: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v443: u64;
	let mut v447: u32;
	let mut v452: u64;
	let mut v453: u32;
	let mut v454: u64;
	let mut v457: u32;
	let mut v458: u64;
	let mut v461: u32;
	let mut v462: u64;
	let mut v465: u32;
	let mut v466: u64;
	let mut v469: u32;
	let mut v470: u64;
	let mut v473: u32;
	let mut v474: u64;
	let mut v477: u32;
	let mut v478: u64;
	let mut v481: u32;
	let mut v482: u64;
	let mut v485: u32;
	let mut v486: u64;
	let mut v489: u32;
	let mut v490: u64;
	let mut v493: u32;
	let mut v494: u64;
	let mut v497: u32;
	let mut v498: u64;
	let mut v501: u32;
	let mut v502: u64;
	let mut v505: u32;
	let mut v506: u64;
	let mut v509: u32;
	let mut v510: u64;
	let mut v513: u32;
	let mut v514: u64;
	let mut v517: u32;
	let mut v518: u64;
	let mut v521: u32;
	let mut v522: u64;
	let mut v525: u32;
	let mut v526: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v533: u32;
	let mut v534: u64;
	let mut v537: u32;
	let mut v538: u64;
	let mut v541: u32;
	let mut v542: u64;
	let mut v545: u32;
	let mut v546: u64;
	let mut v549: u32;
	let mut v550: u64;
	let mut v553: u32;
	let mut v554: u64;
	let mut v557: u32;
	let mut v558: u64;
	let mut v561: u32;
	let mut v562: u64;
	let mut v565: u32;
	let mut v566: u64;
	let mut v569: u32;
	let mut v570: u64;
	let mut v573: u32;
	let mut v574: u64;
	let mut v577: u32;
	let mut v578: u64;
	let mut v581: u32;
	let mut v582: u64;
	let mut v583: u32;
	let mut v584: u64;
	let mut v586: u64;
	let mut v590: u32;
	let mut v595: u64;
	let mut v596: u32;
	let mut v597: u64;
	let mut v600: u32;
	let mut v601: u64;
	let mut v604: u32;
	let mut v605: u64;
	let mut v608: u32;
	let mut v609: u64;
	let mut v612: u32;
	let mut v613: u64;
	let mut v616: u32;
	let mut v617: u64;
	let mut v620: u32;
	let mut v621: u64;
	let mut v624: u32;
	let mut v625: u64;
	let mut v628: u32;
	let mut v629: u64;
	let mut v632: u32;
	let mut v633: u64;
	let mut v636: u32;
	let mut v637: u64;
	let mut v640: u32;
	let mut v641: u64;
	let mut v644: u32;
	let mut v645: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v652: u32;
	let mut v653: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v660: u32;
	let mut v661: u64;
	let mut v664: u32;
	let mut v665: u64;
	let mut v668: u32;
	let mut v669: u64;
	let mut v672: u32;
	let mut v673: u64;
	let mut v676: u32;
	let mut v677: u64;
	let mut v680: u32;
	let mut v681: u64;
	let mut v684: u32;
	let mut v685: u64;
	let mut v688: u32;
	let mut v689: u64;
	let mut v692: u32;
	let mut v693: u64;
	let mut v696: u32;
	let mut v697: u64;
	let mut v700: u32;
	let mut v701: u64;
	let mut v704: u32;
	let mut v705: u64;
	let mut v708: u32;
	let mut v709: u64;
	let mut v712: u32;
	let mut v713: u64;
	let mut v716: u32;
	let mut v717: u64;
	let mut v720: u32;
	let mut v721: u64;
	let mut v724: u32;
	let mut v725: u64;
	let mut v726: u32;
	let mut v727: u64;
	let mut v729: u64;
	let mut v733: u32;
	let mut v738: u64;
	let mut v739: u32;
	let mut v740: u64;
	let mut v743: u32;
	let mut v744: u64;
	let mut v747: u32;
	let mut v748: u64;
	let mut v751: u32;
	let mut v752: u64;
	let mut v755: u32;
	let mut v756: u64;
	let mut v759: u32;
	let mut v760: u64;
	let mut v763: u32;
	let mut v764: u64;
	let mut v767: u32;
	let mut v768: u64;
	let mut v771: u32;
	let mut v772: u64;
	let mut v775: u32;
	let mut v776: u64;
	let mut v779: u32;
	let mut v780: u64;
	let mut v783: u32;
	let mut v784: u64;
	let mut v787: u32;
	let mut v788: u64;
	let mut v791: u32;
	let mut v792: u64;
	let mut v795: u32;
	let mut v796: u64;
	let mut v799: u32;
	let mut v800: u64;
	let mut v803: u32;
	let mut v804: u64;
	let mut v807: u32;
	let mut v808: u64;
	let mut v811: u32;
	let mut v812: u64;
	let mut v815: u32;
	let mut v816: u64;
	let mut v819: u32;
	let mut v820: u64;
	let mut v823: u32;
	let mut v824: u64;
	let mut v827: u32;
	let mut v828: u64;
	let mut v831: u32;
	let mut v832: u64;
	let mut v835: u32;
	let mut v836: u64;
	let mut v839: u32;
	let mut v840: u64;
	let mut v843: u32;
	let mut v844: u64;
	let mut v847: u32;
	let mut v848: u64;
	let mut v851: u32;
	let mut v852: u64;
	let mut v855: u32;
	let mut v856: u64;
	let mut v859: u32;
	let mut v860: u64;
	let mut v863: u32;
	let mut v864: u64;
	let mut v867: u32;
	let mut v868: u64;
	let mut v869: u32;
	let mut v870: u64;
	let mut v872: u64;
	let mut v876: u32;
	let mut v881: u64;
	let mut v882: u32;
	let mut v883: u64;
	let mut v886: u32;
	let mut v887: u64;
	let mut v890: u32;
	let mut v891: u64;
	let mut v894: u32;
	let mut v895: u64;
	let mut v898: u32;
	let mut v899: u64;
	let mut v902: u32;
	let mut v903: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v914: u32;
	let mut v915: u64;
	let mut v918: u32;
	let mut v919: u64;
	let mut v922: u32;
	let mut v923: u64;
	let mut v926: u32;
	let mut v927: u64;
	let mut v930: u32;
	let mut v931: u64;
	let mut v934: u32;
	let mut v935: u64;
	let mut v938: u32;
	let mut v939: u64;
	let mut v942: u32;
	let mut v943: u64;
	let mut v946: u32;
	let mut v947: u64;
	let mut v950: u32;
	let mut v951: u64;
	let mut v954: u32;
	let mut v955: u64;
	let mut v958: u32;
	let mut v959: u64;
	let mut v962: u32;
	let mut v963: u64;
	let mut v966: u32;
	let mut v967: u64;
	let mut v970: u32;
	let mut v971: u64;
	let mut v974: u32;
	let mut v975: u64;
	let mut v978: u32;
	let mut v979: u64;
	let mut v982: u32;
	let mut v983: u64;
	let mut v986: u32;
	let mut v987: u64;
	let mut v990: u32;
	let mut v991: u64;
	let mut v994: u32;
	let mut v995: u64;
	let mut v998: u32;
	let mut v999: u64;
	let mut v1002: u32;
	let mut v1003: u64;
	let mut v1006: u32;
	let mut v1007: u64;
	let mut v1010: u32;
	let mut v1011: u64;
	let mut v1012: u32;
	let mut v1013: u64;
	let mut v1015: u64;
	let mut v1019: u32;
	let mut v1024: u64;
	let mut v1025: u32;
	let mut v1026: u64;
	let mut v1029: u32;
	let mut v1030: u64;
	let mut v1033: u32;
	let mut v1034: u64;
	let mut v1037: u32;
	let mut v1038: u64;
	let mut v1041: u32;
	let mut v1042: u64;
	let mut v1045: u32;
	let mut v1046: u64;
	let mut v1049: u32;
	let mut v1050: u64;
	let mut v1053: u32;
	let mut v1054: u64;
	let mut v1057: u32;
	let mut v1058: u64;
	let mut v1061: u32;
	let mut v1062: u64;
	let mut v1065: u32;
	let mut v1066: u64;
	let mut v1069: u32;
	let mut v1070: u64;
	let mut v1073: u32;
	let mut v1074: u64;
	let mut v1077: u32;
	let mut v1078: u64;
	let mut v1081: u32;
	let mut v1082: u64;
	let mut v1085: u32;
	let mut v1086: u64;
	let mut v1089: u32;
	let mut v1090: u64;
	let mut v1093: u32;
	let mut v1094: u64;
	let mut v1097: u32;
	let mut v1098: u64;
	let mut v1101: u32;
	let mut v1102: u64;
	let mut v1105: u32;
	let mut v1106: u64;
	let mut v1109: u32;
	let mut v1110: u64;
	let mut v1113: u32;
	let mut v1114: u64;
	let mut v1117: u32;
	let mut v1118: u64;
	let mut v1121: u32;
	let mut v1122: u64;
	let mut v1125: u32;
	let mut v1126: u64;
	let mut v1129: u32;
	let mut v1130: u64;
	let mut v1133: u32;
	let mut v1134: u64;
	let mut v1137: u32;
	let mut v1138: u64;
	let mut v1141: u32;
	let mut v1142: u64;
	let mut v1145: u32;
	let mut v1146: u64;
	let mut v1149: u32;
	let mut v1150: u64;
	let mut v1153: u32;
	let mut v1154: u64;
	let mut v1155: u32;
	let mut v1156: u64;
	let mut v1158: u64;
	let mut v1162: u32;
	let mut v1167: u64;
	let mut v1168: u32;
	let mut v1169: u64;
	let mut v1172: u32;
	let mut v1173: u64;
	let mut v1176: u32;
	let mut v1177: u64;
	let mut v1180: u32;
	let mut v1181: u64;
	let mut v1184: u32;
	let mut v1185: u64;
	let mut v1188: u32;
	let mut v1189: u64;
	let mut v1192: u32;
	let mut v1193: u64;
	let mut v1196: u32;
	let mut v1197: u64;
	let mut v1200: u32;
	let mut v1201: u64;
	let mut v1204: u32;
	let mut v1205: u64;
	let mut v1208: u32;
	let mut v1209: u64;
	let mut v1212: u32;
	let mut v1213: u64;
	let mut v1216: u32;
	let mut v1217: u64;
	let mut v1220: u32;
	let mut v1221: u64;
	let mut v1224: u32;
	let mut v1225: u64;
	let mut v1228: u32;
	let mut v1229: u64;
	let mut v1232: u32;
	let mut v1233: u64;
	let mut v1236: u32;
	let mut v1237: u64;
	let mut v1240: u32;
	let mut v1241: u64;
	let mut v1244: u32;
	let mut v1245: u64;
	let mut v1248: u32;
	let mut v1249: u64;
	let mut v1252: u32;
	let mut v1253: u64;
	let mut v1256: u32;
	let mut v1257: u64;
	let mut v1260: u32;
	let mut v1261: u64;
	let mut v1264: u32;
	let mut v1265: u64;
	let mut v1268: u32;
	let mut v1269: u64;
	let mut v1272: u32;
	let mut v1273: u64;
	let mut v1276: u32;
	let mut v1277: u64;
	let mut v1280: u32;
	let mut v1281: u64;
	let mut v1284: u32;
	let mut v1285: u64;
	let mut v1288: u32;
	let mut v1289: u64;
	let mut v1292: u32;
	let mut v1293: u64;
	let mut v1296: u32;
	let mut v1297: u64;
	let mut v1298: u32;
	let mut v1299: u64;
	let mut v1301: u64;
	let mut v1305: u32;
	let mut v1310: u64;
	let mut v1311: u32;
	let mut v1312: u64;
	let mut v1315: u32;
	let mut v1316: u64;
	let mut v1319: u32;
	let mut v1320: u64;
	let mut v1323: u32;
	let mut v1324: u64;
	let mut v1327: u32;
	let mut v1328: u64;
	let mut v1331: u32;
	let mut v1332: u64;
	let mut v1335: u32;
	let mut v1336: u64;
	let mut v1339: u32;
	let mut v1340: u64;
	let mut v1343: u32;
	let mut v1344: u64;
	let mut v1347: u32;
	let mut v1348: u64;
	let mut v1351: u32;
	let mut v1352: u64;
	let mut v1355: u32;
	let mut v1356: u64;
	let mut v1359: u32;
	let mut v1360: u64;
	let mut v1363: u32;
	let mut v1364: u64;
	let mut v1367: u32;
	let mut v1368: u64;
	let mut v1371: u32;
	let mut v1372: u64;
	let mut v1375: u32;
	let mut v1376: u64;
	let mut v1379: u32;
	let mut v1380: u64;
	let mut v1383: u32;
	let mut v1384: u64;
	let mut v1387: u32;
	let mut v1388: u64;
	let mut v1391: u32;
	let mut v1392: u64;
	let mut v1395: u32;
	let mut v1396: u64;
	let mut v1399: u32;
	let mut v1400: u64;
	let mut v1403: u32;
	let mut v1404: u64;
	let mut v1407: u32;
	let mut v1408: u64;
	let mut v1411: u32;
	let mut v1412: u64;
	let mut v1415: u32;
	let mut v1416: u64;
	let mut v1419: u32;
	let mut v1420: u64;
	let mut v1423: u32;
	let mut v1424: u64;
	let mut v1427: u32;
	let mut v1428: u64;
	let mut v1431: u32;
	let mut v1432: u64;
	let mut v1435: u32;
	let mut v1436: u64;
	let mut v1439: u32;
	let mut v1440: u64;
	let mut v1441: u32;
	let mut v1442: u64;
	let mut v1444: u64;
	v41 = k;
	v94 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v96 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v97 = (((a3 as u64)) as *const u32).read_unaligned();
	v98 = (cx.fp as u64).wrapping_add(7936);
	v99 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v101 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v101 as u64) as *const u8, (v99 as u64) as *mut u8, 176);
	core::ptr::copy((v99 as u64) as *const u8, (v98 as u64) as *mut u8, 176);
	v105 = (((v99.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v106 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, a27);
	if ((v106 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v110 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v41, a5, a3, v106);
			v114 = a1.wrapping_add((((v106.wrapping_mul(v94) as u64)).wrapping_mul(4u64)));
			v117 = a2.wrapping_add(((v106.wrapping_mul(v96) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = a4.wrapping_add(v123);
			v125 = a5.wrapping_add(v123);
			v128 = add_r(splat(a27.wrapping_sub(v110).wrapping_mul(16u32) as u32), a28);
			v133 = (((v124.wrapping_add((((0u32.wrapping_add(v97) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v134 = cge_r(v128, splat(v133 as u32));
			v135 = v134;
			v136 = bic_r(v41, v135);
			v137 = any(&v136);
			if v137 {
				'b8: {
					v140 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v141 = (v140 != 0u32);
					if v141 {
						v156 = splat(if v141 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v152 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v154 = bsl_r(v136, splat(if ((v152 != 0u32)) { u32::MAX } else { 0 }), splat(if v141 { u32::MAX } else { 0 }));
						v156 = v154;
						break 'b8;
					}
				}
				v157 = bsl_r(v136, v156, v134);
				v144 = v157;
				break 'b7;
			} else {
				v144 = v134;
				break 'b7;
			}
		}
		v145 = v144;
		v146 = and_r(v41, v145);
		v147 = bic_r(v41, v146);
		v148 = any(&v147);
		if v148 {
			'b13: {
				v159 = v117.wrapping_add(16u64);
				v160 = (((v159 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v166 = v114.wrapping_add(16u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v167);
					(((v168.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v171 = (((v166 as u64)) as *const u32).read_unaligned();
					v172 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v171);
					(((v172.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v175 = (((v166 as u64)) as *const u32).read_unaligned();
					v176 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v175);
					(((v176.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v179 = (((v166 as u64)) as *const u32).read_unaligned();
					v180 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v179);
					(((v180.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v183 = (((v166 as u64)) as *const u32).read_unaligned();
					v184 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v183);
					(((v184.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v187 = (((v166 as u64)) as *const u32).read_unaligned();
					v188 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v187);
					(((v188.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v191 = (((v166 as u64)) as *const u32).read_unaligned();
					v192 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v191);
					(((v192.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v195 = (((v166 as u64)) as *const u32).read_unaligned();
					v196 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v195);
					(((v196.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v199 = (((v166 as u64)) as *const u32).read_unaligned();
					v200 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v199);
					(((v200.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v203 = (((v166 as u64)) as *const u32).read_unaligned();
					v204 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v203);
					(((v204.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v207 = (((v166 as u64)) as *const u32).read_unaligned();
					v208 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v207);
					(((v208.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v211 = (((v166 as u64)) as *const u32).read_unaligned();
					v212 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v211);
					(((v212.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v215 = (((v166 as u64)) as *const u32).read_unaligned();
					v216 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v215);
					(((v216.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v219 = (((v166 as u64)) as *const u32).read_unaligned();
					v220 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v219);
					(((v220.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v223 = (((v166 as u64)) as *const u32).read_unaligned();
					v224 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v223);
					(((v224.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v227 = (((v166 as u64)) as *const u32).read_unaligned();
					v228 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v227);
					(((v228.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v231 = (((v166 as u64)) as *const u32).read_unaligned();
					v232 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v231);
					(((v232.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v235 = (((v166 as u64)) as *const u32).read_unaligned();
					v236 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v235);
					(((v236.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v239 = (((v166 as u64)) as *const u32).read_unaligned();
					v240 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v239);
					(((v240.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v243 = (((v166 as u64)) as *const u32).read_unaligned();
					v244 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v243);
					(((v244.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v247 = (((v166 as u64)) as *const u32).read_unaligned();
					v248 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v247);
					(((v248.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v251 = (((v166 as u64)) as *const u32).read_unaligned();
					v252 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v251);
					(((v252.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v255 = (((v166 as u64)) as *const u32).read_unaligned();
					v256 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v255);
					(((v256.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v259 = (((v166 as u64)) as *const u32).read_unaligned();
					v260 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v259);
					(((v260.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v263 = (((v166 as u64)) as *const u32).read_unaligned();
					v264 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v263);
					(((v264.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v267 = (((v166 as u64)) as *const u32).read_unaligned();
					v268 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v267);
					(((v268.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v271 = (((v166 as u64)) as *const u32).read_unaligned();
					v272 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v271);
					(((v272.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v275 = (((v166 as u64)) as *const u32).read_unaligned();
					v276 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v275);
					(((v276.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v279 = (((v166 as u64)) as *const u32).read_unaligned();
					v280 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v279);
					(((v280.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v283 = (((v166 as u64)) as *const u32).read_unaligned();
					v284 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v283);
					(((v284.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v287 = (((v166 as u64)) as *const u32).read_unaligned();
					v288 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v287);
					(((v288.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v291 = (((v166 as u64)) as *const u32).read_unaligned();
					v292 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v291);
					(((v292.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v295 = (((v166 as u64)) as *const u32).read_unaligned();
					v296 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v295);
					v297 = (((v166 as u64)) as *const u32).read_unaligned();
					v298 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v297);
					v300 = (((v298.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v296, v300);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v304 = (((v159 as u64)) as *const u32).read_unaligned();
				if ((((v304.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v309 = v114.wrapping_add(20u64);
					v310 = (((v309 as u64)) as *const u32).read_unaligned();
					v311 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v310);
					(((v311.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v314 = (((v309 as u64)) as *const u32).read_unaligned();
					v315 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v314);
					(((v315.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v318 = (((v309 as u64)) as *const u32).read_unaligned();
					v319 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v318);
					(((v319.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v322 = (((v309 as u64)) as *const u32).read_unaligned();
					v323 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v322);
					(((v323.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v326 = (((v309 as u64)) as *const u32).read_unaligned();
					v327 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v326);
					(((v327.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v330 = (((v309 as u64)) as *const u32).read_unaligned();
					v331 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v330);
					(((v331.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v334 = (((v309 as u64)) as *const u32).read_unaligned();
					v335 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v334);
					(((v335.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v338 = (((v309 as u64)) as *const u32).read_unaligned();
					v339 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v338);
					(((v339.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v342 = (((v309 as u64)) as *const u32).read_unaligned();
					v343 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v342);
					(((v343.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v346 = (((v309 as u64)) as *const u32).read_unaligned();
					v347 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v346);
					(((v347.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v350 = (((v309 as u64)) as *const u32).read_unaligned();
					v351 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v350);
					(((v351.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v354 = (((v309 as u64)) as *const u32).read_unaligned();
					v355 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v354);
					(((v355.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v358 = (((v309 as u64)) as *const u32).read_unaligned();
					v359 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v358);
					(((v359.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v362 = (((v309 as u64)) as *const u32).read_unaligned();
					v363 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v362);
					(((v363.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v366 = (((v309 as u64)) as *const u32).read_unaligned();
					v367 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v366);
					(((v367.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v370 = (((v309 as u64)) as *const u32).read_unaligned();
					v371 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v370);
					(((v371.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v374 = (((v309 as u64)) as *const u32).read_unaligned();
					v375 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v374);
					(((v375.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v378 = (((v309 as u64)) as *const u32).read_unaligned();
					v379 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v378);
					(((v379.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v382 = (((v309 as u64)) as *const u32).read_unaligned();
					v383 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v382);
					(((v383.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v386 = (((v309 as u64)) as *const u32).read_unaligned();
					v387 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v386);
					(((v387.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v390 = (((v309 as u64)) as *const u32).read_unaligned();
					v391 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v390);
					(((v391.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v394 = (((v309 as u64)) as *const u32).read_unaligned();
					v395 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v394);
					(((v395.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v398 = (((v309 as u64)) as *const u32).read_unaligned();
					v399 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v398);
					(((v399.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v402 = (((v309 as u64)) as *const u32).read_unaligned();
					v403 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v402);
					(((v403.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v406 = (((v309 as u64)) as *const u32).read_unaligned();
					v407 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v406);
					(((v407.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v410 = (((v309 as u64)) as *const u32).read_unaligned();
					v411 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v410);
					(((v411.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v414 = (((v309 as u64)) as *const u32).read_unaligned();
					v415 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v414);
					(((v415.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v418 = (((v309 as u64)) as *const u32).read_unaligned();
					v419 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v418);
					(((v419.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v422 = (((v309 as u64)) as *const u32).read_unaligned();
					v423 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v422);
					(((v423.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v426 = (((v309 as u64)) as *const u32).read_unaligned();
					v427 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v426);
					(((v427.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v430 = (((v309 as u64)) as *const u32).read_unaligned();
					v431 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v430);
					(((v431.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v434 = (((v309 as u64)) as *const u32).read_unaligned();
					v435 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v434);
					(((v435.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v438 = (((v309 as u64)) as *const u32).read_unaligned();
					v439 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v438);
					v440 = (((v309 as u64)) as *const u32).read_unaligned();
					v441 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v440);
					v443 = (((v441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v439, v443);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v447 = (((v159 as u64)) as *const u32).read_unaligned();
				if ((((v447.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v452 = v114.wrapping_add(24u64);
					v453 = (((v452 as u64)) as *const u32).read_unaligned();
					v454 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v453);
					(((v454.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v457 = (((v452 as u64)) as *const u32).read_unaligned();
					v458 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v457);
					(((v458.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v461 = (((v452 as u64)) as *const u32).read_unaligned();
					v462 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v461);
					(((v462.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v465 = (((v452 as u64)) as *const u32).read_unaligned();
					v466 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v465);
					(((v466.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v469 = (((v452 as u64)) as *const u32).read_unaligned();
					v470 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v469);
					(((v470.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v473 = (((v452 as u64)) as *const u32).read_unaligned();
					v474 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v473);
					(((v474.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v477 = (((v452 as u64)) as *const u32).read_unaligned();
					v478 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v477);
					(((v478.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v481 = (((v452 as u64)) as *const u32).read_unaligned();
					v482 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v481);
					(((v482.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v485 = (((v452 as u64)) as *const u32).read_unaligned();
					v486 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v485);
					(((v486.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v489 = (((v452 as u64)) as *const u32).read_unaligned();
					v490 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v489);
					(((v490.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v493 = (((v452 as u64)) as *const u32).read_unaligned();
					v494 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v493);
					(((v494.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v497 = (((v452 as u64)) as *const u32).read_unaligned();
					v498 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v497);
					(((v498.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v501 = (((v452 as u64)) as *const u32).read_unaligned();
					v502 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v501);
					(((v502.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v505 = (((v452 as u64)) as *const u32).read_unaligned();
					v506 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v505);
					(((v506.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v509 = (((v452 as u64)) as *const u32).read_unaligned();
					v510 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v509);
					(((v510.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v513 = (((v452 as u64)) as *const u32).read_unaligned();
					v514 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v513);
					(((v514.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v517 = (((v452 as u64)) as *const u32).read_unaligned();
					v518 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v517);
					(((v518.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v521 = (((v452 as u64)) as *const u32).read_unaligned();
					v522 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v521);
					(((v522.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v525 = (((v452 as u64)) as *const u32).read_unaligned();
					v526 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v525);
					(((v526.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v529 = (((v452 as u64)) as *const u32).read_unaligned();
					v530 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v529);
					(((v530.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v533 = (((v452 as u64)) as *const u32).read_unaligned();
					v534 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v533);
					(((v534.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v537 = (((v452 as u64)) as *const u32).read_unaligned();
					v538 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v537);
					(((v538.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v541 = (((v452 as u64)) as *const u32).read_unaligned();
					v542 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v541);
					(((v542.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v545 = (((v452 as u64)) as *const u32).read_unaligned();
					v546 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v545);
					(((v546.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v549 = (((v452 as u64)) as *const u32).read_unaligned();
					v550 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v549);
					(((v550.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v553 = (((v452 as u64)) as *const u32).read_unaligned();
					v554 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v553);
					(((v554.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v557 = (((v452 as u64)) as *const u32).read_unaligned();
					v558 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v557);
					(((v558.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v561 = (((v452 as u64)) as *const u32).read_unaligned();
					v562 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v561);
					(((v562.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v565 = (((v452 as u64)) as *const u32).read_unaligned();
					v566 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v565);
					(((v566.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v569 = (((v452 as u64)) as *const u32).read_unaligned();
					v570 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v569);
					(((v570.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v573 = (((v452 as u64)) as *const u32).read_unaligned();
					v574 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v573);
					(((v574.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v577 = (((v452 as u64)) as *const u32).read_unaligned();
					v578 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v577);
					(((v578.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v581 = (((v452 as u64)) as *const u32).read_unaligned();
					v582 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v581);
					v583 = (((v452 as u64)) as *const u32).read_unaligned();
					v584 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v583);
					v586 = (((v584.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v582, v586);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v590 = (((v159 as u64)) as *const u32).read_unaligned();
				if ((((v590.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v595 = v114.wrapping_add(28u64);
					v596 = (((v595 as u64)) as *const u32).read_unaligned();
					v597 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v596);
					(((v597.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v600 = (((v595 as u64)) as *const u32).read_unaligned();
					v601 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v600);
					(((v601.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v604 = (((v595 as u64)) as *const u32).read_unaligned();
					v605 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v604);
					(((v605.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v608 = (((v595 as u64)) as *const u32).read_unaligned();
					v609 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v608);
					(((v609.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v612 = (((v595 as u64)) as *const u32).read_unaligned();
					v613 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v612);
					(((v613.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v616 = (((v595 as u64)) as *const u32).read_unaligned();
					v617 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v616);
					(((v617.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v620 = (((v595 as u64)) as *const u32).read_unaligned();
					v621 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v620);
					(((v621.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v624 = (((v595 as u64)) as *const u32).read_unaligned();
					v625 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v624);
					(((v625.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v628 = (((v595 as u64)) as *const u32).read_unaligned();
					v629 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v628);
					(((v629.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v632 = (((v595 as u64)) as *const u32).read_unaligned();
					v633 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v632);
					(((v633.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v636 = (((v595 as u64)) as *const u32).read_unaligned();
					v637 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v636);
					(((v637.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v640 = (((v595 as u64)) as *const u32).read_unaligned();
					v641 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v640);
					(((v641.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v644 = (((v595 as u64)) as *const u32).read_unaligned();
					v645 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v644);
					(((v645.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v648 = (((v595 as u64)) as *const u32).read_unaligned();
					v649 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v648);
					(((v649.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v652 = (((v595 as u64)) as *const u32).read_unaligned();
					v653 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v652);
					(((v653.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v656 = (((v595 as u64)) as *const u32).read_unaligned();
					v657 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v656);
					(((v657.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v660 = (((v595 as u64)) as *const u32).read_unaligned();
					v661 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v660);
					(((v661.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v664 = (((v595 as u64)) as *const u32).read_unaligned();
					v665 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v664);
					(((v665.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v668 = (((v595 as u64)) as *const u32).read_unaligned();
					v669 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v668);
					(((v669.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v672 = (((v595 as u64)) as *const u32).read_unaligned();
					v673 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v672);
					(((v673.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v676 = (((v595 as u64)) as *const u32).read_unaligned();
					v677 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v676);
					(((v677.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v680 = (((v595 as u64)) as *const u32).read_unaligned();
					v681 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v680);
					(((v681.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v684 = (((v595 as u64)) as *const u32).read_unaligned();
					v685 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v684);
					(((v685.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v688 = (((v595 as u64)) as *const u32).read_unaligned();
					v689 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v688);
					(((v689.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v692 = (((v595 as u64)) as *const u32).read_unaligned();
					v693 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v692);
					(((v693.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v696 = (((v595 as u64)) as *const u32).read_unaligned();
					v697 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v696);
					(((v697.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v700 = (((v595 as u64)) as *const u32).read_unaligned();
					v701 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v700);
					(((v701.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v704 = (((v595 as u64)) as *const u32).read_unaligned();
					v705 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v704);
					(((v705.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v708 = (((v595 as u64)) as *const u32).read_unaligned();
					v709 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v708);
					(((v709.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v712 = (((v595 as u64)) as *const u32).read_unaligned();
					v713 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v712);
					(((v713.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v716 = (((v595 as u64)) as *const u32).read_unaligned();
					v717 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v716);
					(((v717.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v720 = (((v595 as u64)) as *const u32).read_unaligned();
					v721 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v720);
					(((v721.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v724 = (((v595 as u64)) as *const u32).read_unaligned();
					v725 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v724);
					v726 = (((v595 as u64)) as *const u32).read_unaligned();
					v727 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v726);
					v729 = (((v727.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v725, v729);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v733 = (((v159 as u64)) as *const u32).read_unaligned();
				if ((((v733.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v738 = v114.wrapping_add(32u64);
					v739 = (((v738 as u64)) as *const u32).read_unaligned();
					v740 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v739);
					(((v740.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v743 = (((v738 as u64)) as *const u32).read_unaligned();
					v744 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v743);
					(((v744.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v747 = (((v738 as u64)) as *const u32).read_unaligned();
					v748 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v747);
					(((v748.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v751 = (((v738 as u64)) as *const u32).read_unaligned();
					v752 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v751);
					(((v752.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v755 = (((v738 as u64)) as *const u32).read_unaligned();
					v756 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v755);
					(((v756.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v759 = (((v738 as u64)) as *const u32).read_unaligned();
					v760 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v759);
					(((v760.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v763 = (((v738 as u64)) as *const u32).read_unaligned();
					v764 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v763);
					(((v764.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v767 = (((v738 as u64)) as *const u32).read_unaligned();
					v768 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v767);
					(((v768.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v771 = (((v738 as u64)) as *const u32).read_unaligned();
					v772 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v771);
					(((v772.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v775 = (((v738 as u64)) as *const u32).read_unaligned();
					v776 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v775);
					(((v776.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v779 = (((v738 as u64)) as *const u32).read_unaligned();
					v780 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v779);
					(((v780.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v783 = (((v738 as u64)) as *const u32).read_unaligned();
					v784 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v783);
					(((v784.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v787 = (((v738 as u64)) as *const u32).read_unaligned();
					v788 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v787);
					(((v788.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v791 = (((v738 as u64)) as *const u32).read_unaligned();
					v792 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v791);
					(((v792.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v795 = (((v738 as u64)) as *const u32).read_unaligned();
					v796 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v795);
					(((v796.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v799 = (((v738 as u64)) as *const u32).read_unaligned();
					v800 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v799);
					(((v800.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v803 = (((v738 as u64)) as *const u32).read_unaligned();
					v804 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v803);
					(((v804.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v807 = (((v738 as u64)) as *const u32).read_unaligned();
					v808 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v807);
					(((v808.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v811 = (((v738 as u64)) as *const u32).read_unaligned();
					v812 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v811);
					(((v812.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v815 = (((v738 as u64)) as *const u32).read_unaligned();
					v816 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v815);
					(((v816.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v819 = (((v738 as u64)) as *const u32).read_unaligned();
					v820 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v819);
					(((v820.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v823 = (((v738 as u64)) as *const u32).read_unaligned();
					v824 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v823);
					(((v824.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v827 = (((v738 as u64)) as *const u32).read_unaligned();
					v828 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v827);
					(((v828.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v831 = (((v738 as u64)) as *const u32).read_unaligned();
					v832 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v831);
					(((v832.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v835 = (((v738 as u64)) as *const u32).read_unaligned();
					v836 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v835);
					(((v836.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v839 = (((v738 as u64)) as *const u32).read_unaligned();
					v840 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v839);
					(((v840.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v843 = (((v738 as u64)) as *const u32).read_unaligned();
					v844 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v843);
					(((v844.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v847 = (((v738 as u64)) as *const u32).read_unaligned();
					v848 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v847);
					(((v848.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v851 = (((v738 as u64)) as *const u32).read_unaligned();
					v852 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v851);
					(((v852.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v855 = (((v738 as u64)) as *const u32).read_unaligned();
					v856 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v855);
					(((v856.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v859 = (((v738 as u64)) as *const u32).read_unaligned();
					v860 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v859);
					(((v860.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v863 = (((v738 as u64)) as *const u32).read_unaligned();
					v864 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v863);
					(((v864.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v867 = (((v738 as u64)) as *const u32).read_unaligned();
					v868 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v867);
					v869 = (((v738 as u64)) as *const u32).read_unaligned();
					v870 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v869);
					v872 = (((v870.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v868, v872);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v876 = (((v159 as u64)) as *const u32).read_unaligned();
				if ((((v876.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v881 = v114.wrapping_add(36u64);
					v882 = (((v881 as u64)) as *const u32).read_unaligned();
					v883 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v882);
					(((v883.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v886 = (((v881 as u64)) as *const u32).read_unaligned();
					v887 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v886);
					(((v887.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v890 = (((v881 as u64)) as *const u32).read_unaligned();
					v891 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v890);
					(((v891.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v894 = (((v881 as u64)) as *const u32).read_unaligned();
					v895 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v894);
					(((v895.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v898 = (((v881 as u64)) as *const u32).read_unaligned();
					v899 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v898);
					(((v899.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v902 = (((v881 as u64)) as *const u32).read_unaligned();
					v903 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v902);
					(((v903.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v906 = (((v881 as u64)) as *const u32).read_unaligned();
					v907 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v906);
					(((v907.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v910 = (((v881 as u64)) as *const u32).read_unaligned();
					v911 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v910);
					(((v911.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v914 = (((v881 as u64)) as *const u32).read_unaligned();
					v915 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v914);
					(((v915.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v918 = (((v881 as u64)) as *const u32).read_unaligned();
					v919 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v918);
					(((v919.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v922 = (((v881 as u64)) as *const u32).read_unaligned();
					v923 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v922);
					(((v923.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v926 = (((v881 as u64)) as *const u32).read_unaligned();
					v927 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v926);
					(((v927.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v930 = (((v881 as u64)) as *const u32).read_unaligned();
					v931 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v930);
					(((v931.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v934 = (((v881 as u64)) as *const u32).read_unaligned();
					v935 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v934);
					(((v935.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v938 = (((v881 as u64)) as *const u32).read_unaligned();
					v939 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v938);
					(((v939.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v942 = (((v881 as u64)) as *const u32).read_unaligned();
					v943 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v942);
					(((v943.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v946 = (((v881 as u64)) as *const u32).read_unaligned();
					v947 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v946);
					(((v947.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v950 = (((v881 as u64)) as *const u32).read_unaligned();
					v951 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v950);
					(((v951.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v954 = (((v881 as u64)) as *const u32).read_unaligned();
					v955 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v954);
					(((v955.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v958 = (((v881 as u64)) as *const u32).read_unaligned();
					v959 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v958);
					(((v959.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v962 = (((v881 as u64)) as *const u32).read_unaligned();
					v963 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v962);
					(((v963.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v966 = (((v881 as u64)) as *const u32).read_unaligned();
					v967 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v966);
					(((v967.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v970 = (((v881 as u64)) as *const u32).read_unaligned();
					v971 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v970);
					(((v971.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v974 = (((v881 as u64)) as *const u32).read_unaligned();
					v975 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v974);
					(((v975.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v978 = (((v881 as u64)) as *const u32).read_unaligned();
					v979 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v978);
					(((v979.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v982 = (((v881 as u64)) as *const u32).read_unaligned();
					v983 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v982);
					(((v983.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v986 = (((v881 as u64)) as *const u32).read_unaligned();
					v987 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v986);
					(((v987.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v990 = (((v881 as u64)) as *const u32).read_unaligned();
					v991 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v990);
					(((v991.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v994 = (((v881 as u64)) as *const u32).read_unaligned();
					v995 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v994);
					(((v995.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v998 = (((v881 as u64)) as *const u32).read_unaligned();
					v999 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v998);
					(((v999.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1002 = (((v881 as u64)) as *const u32).read_unaligned();
					v1003 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1002);
					(((v1003.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1006 = (((v881 as u64)) as *const u32).read_unaligned();
					v1007 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1006);
					(((v1007.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1010 = (((v881 as u64)) as *const u32).read_unaligned();
					v1011 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1010);
					v1012 = (((v881 as u64)) as *const u32).read_unaligned();
					v1013 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v1012);
					v1015 = (((v1013.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v1011, v1015);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1019 = (((v159 as u64)) as *const u32).read_unaligned();
				if ((((v1019.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1024 = v114.wrapping_add(40u64);
					v1025 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1026 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1025);
					(((v1026.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1029 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1030 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1029);
					(((v1030.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1033 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1034 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1033);
					(((v1034.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1037 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1038 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1037);
					(((v1038.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1041 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1042 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1041);
					(((v1042.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1045 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1046 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1045);
					(((v1046.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1049 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1050 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1049);
					(((v1050.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1053 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1054 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1053);
					(((v1054.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1057 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1058 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1057);
					(((v1058.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1061 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1062 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1061);
					(((v1062.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1065 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1066 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1065);
					(((v1066.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1069 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1070 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1069);
					(((v1070.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1073 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1074 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1073);
					(((v1074.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1077 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1078 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1077);
					(((v1078.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1081 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1082 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1081);
					(((v1082.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1085 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1086 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1085);
					(((v1086.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1089 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1090 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1089);
					(((v1090.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1093 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1094 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1093);
					(((v1094.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1097 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1098 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1097);
					(((v1098.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1101 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1102 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1101);
					(((v1102.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1105 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1106 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1105);
					(((v1106.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1109 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1110 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1109);
					(((v1110.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1113 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1114 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1113);
					(((v1114.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1117 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1118 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1117);
					(((v1118.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1121 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1122 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1121);
					(((v1122.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1125 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1126 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1125);
					(((v1126.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1129 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1130 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1129);
					(((v1130.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1133 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1134 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1133);
					(((v1134.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1137 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1138 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1137);
					(((v1138.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1141 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1142 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1141);
					(((v1142.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1145 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1146 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1145);
					(((v1146.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1149 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1150 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1149);
					(((v1150.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1153 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1154 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1153);
					v1155 = (((v1024 as u64)) as *const u32).read_unaligned();
					v1156 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v1155);
					v1158 = (((v1156.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v1154, v1158);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			'b34: {
				v1162 = (((v159 as u64)) as *const u32).read_unaligned();
				if ((((v1162.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					v1167 = v114.wrapping_add(44u64);
					v1168 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1169 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1168);
					(((v1169.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1172 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1173 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1172);
					(((v1173.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1176 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1177 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1176);
					(((v1177.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1180 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1181 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1180);
					(((v1181.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1184 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1185 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1184);
					(((v1185.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1188 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1189 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1188);
					(((v1189.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1192 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1193 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1192);
					(((v1193.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1196 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1197 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1196);
					(((v1197.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1200 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1201 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1200);
					(((v1201.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1204 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1205 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1204);
					(((v1205.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1208 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1209 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1208);
					(((v1209.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1212 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1213 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1212);
					(((v1213.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1216 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1217 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1216);
					(((v1217.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1220 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1221 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1220);
					(((v1221.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1224 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1225 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1224);
					(((v1225.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1228 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1229 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1228);
					(((v1229.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1232 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1233 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1232);
					(((v1233.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1236 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1237 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1236);
					(((v1237.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1240 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1241 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1240);
					(((v1241.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1244 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1245 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1244);
					(((v1245.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1248 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1249 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1248);
					(((v1249.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1252 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1253 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1252);
					(((v1253.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1256 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1257 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1256);
					(((v1257.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1260 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1261 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1260);
					(((v1261.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1264 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1265 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1264);
					(((v1265.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1268 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1269 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1268);
					(((v1269.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1272 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1273 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1272);
					(((v1273.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1276 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1277 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1276);
					(((v1277.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1280 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1281 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1280);
					(((v1281.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1284 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1285 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1284);
					(((v1285.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1288 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1289 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1288);
					(((v1289.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1292 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1293 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1292);
					(((v1293.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1296 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1297 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1296);
					v1298 = (((v1167 as u64)) as *const u32).read_unaligned();
					v1299 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v1298);
					v1301 = (((v1299.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v1297, v1301);
					break 'b34;
				} else {
					break 'b34;
				}
			}
			v1305 = (((v159 as u64)) as *const u32).read_unaligned();
			if ((((v1305.wrapping_shr(8u32 as u32) & 1u32)) != 0)) {
				v1310 = v114.wrapping_add(48u64);
				v1311 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1312 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1311);
				(((v1312.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
				v1315 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1316 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1315);
				(((v1316.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1319 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1320 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1319);
				(((v1320.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1323 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1324 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1323);
				(((v1324.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1327 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1328 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1327);
				(((v1328.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1331 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1332 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1331);
				(((v1332.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1335 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1336 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1335);
				(((v1336.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1339 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1340 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1339);
				(((v1340.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1343 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1344 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1343);
				(((v1344.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1347 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1348 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1347);
				(((v1348.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1351 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1352 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1351);
				(((v1352.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1355 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1356 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1355);
				(((v1356.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1359 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1360 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1359);
				(((v1360.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v1363 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1364 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1363);
				(((v1364.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
				v1367 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1368 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1367);
				(((v1368.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1371 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1372 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1371);
				(((v1372.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1375 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1376 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1375);
				(((v1376.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1379 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1380 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1379);
				(((v1380.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1383 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1384 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1383);
				(((v1384.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1387 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1388 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1387);
				(((v1388.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1391 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1392 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1391);
				(((v1392.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1395 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1396 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1395);
				(((v1396.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1399 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1400 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1399);
				(((v1400.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1403 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1404 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1403);
				(((v1404.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1407 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1408 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1407);
				(((v1408.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1411 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1412 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1411);
				(((v1412.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1415 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1416 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1415);
				(((v1416.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1419 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1420 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1419);
				(((v1420.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1423 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1424 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1423);
				(((v1424.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1427 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1428 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1427);
				(((v1428.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1431 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1432 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1431);
				(((v1432.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1435 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1436 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1435);
				(((v1436.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1439 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1440 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v98, v1439);
				v1441 = (((v1310 as u64)) as *const u32).read_unaligned();
				v1442 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v105, v1441);
				v1444 = (((v1442.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v147, v1440, v1444);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `own_print`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28094a34434abd9e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = i030cb1e367a80c47(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28b344b54c943eb8(cx: Cx) {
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
	if28051a14c0395b5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28c02a7da7bf60d5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	v0 = k;
	v18 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = ie68ae278c670d31c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

