//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `decompressRowsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f97664220b5ee98(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v7: R<1>;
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
	let mut v77: R<1>;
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
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: i64;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v189: R<2>;
	let mut v187: R<2>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v244: R<1>;
	let mut v250: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v237: R<1>;
	let mut v239: f32;
	let mut v251: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v261: R<2>;
	let mut v265: R<1>;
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
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 1])));
					v144 = lo::<1, 2>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<1, 2>(sub64(v142, cat_w(R([{ let r = 0usize; vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
						v158 = sub_r(splat(v93 as u32), v157);
						v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
						v164 = shrv64(v162, and_r(lo::<1, 2>(cat_w(v148, R([vdupq_n_u32(0); 1]))), splat(63)));
						v166 = cgt_r(v158, splat(0u32 as u32));
						v167 = and_r(v152, v166);
						v168 = add_r(v144, splat(1u32 as u32));
						v172 = ld_u64(base_on(&v167, 0u64.wrapping_add((v9 as u64))), ix_on(v167, v168), 8);
						v178 = bsl_w(v152, and_r(bsl_w(v167, orr_r(v164, shlv64(v172, and_r(lo::<1, 2>(cat_w(v157, R([vdupq_n_u32(0); 1]))), splat(63)))), v164), splat64(v102 as u64)), splat64(0u64 as u64));
						v181 = v178;
						break 'b29;
					} else {
						v181 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v103 == 0u32)) {
						v184 = cat_w(v125, R([vdupq_n_u32(0); 1]));
						v189 = v184;
						break 'b32;
					} else {
						v187 = and_r(v181, splat64(((v111 as u64)) as u64));
						v189 = v187;
						break 'b32;
					}
				}
				'b35: {
					v191 = bsl_r(v136, (lo::<1, 2>(v189)), v126);
					v192 = (v38 as u64);
					v193 = shr64(v181, (v192 as u32) % 64);
					v196 = lo::<1, 2>(and_r(v193, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v200 = R([{ let r = 0usize; vfmulq_f32_bits(R([{ let r = 0usize; vcvtq_f32_u32_bits(v196.0[r]) }]).0[r], splat(v44.to_bits()).0[r]) }]);
						v204 = v200;
						break 'b35;
					} else {
						if ((v42 == (2i64 as i32))) {
							v230 = v196;
							v204 = v230;
							break 'b35;
						} else {
							if ((v42 == (1i64 as i32))) {
								v237 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v10 as u64))) as *const u32, v196.0[r], v136.0[r]) }]);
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
					{ let v = v191; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					{ let v = v205; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					{ let v = and_r(v208, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v216 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v219 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v221 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v223 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v224 = bsl_r(v136, v219, v129);
					v225 = bsl_r(v136, v221, v130);
					v226 = bsl_r(v136, v223, v131);
					if ((v46 != 0u32)) {
						v244 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v224.0[r], v136.0[r]) }]);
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
				v254 = add64(splat64(v12 as u64), mul64(cat_w(v251, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v256 = R([{ let r = 0usize; vfmaq_f32_bits(eor_r(v225, splat(0x8000_0000u32)).0[r], v250.0[r], v225.0[r]) }]);
				{ let i = words1(v251); stj_u32(v136, v256, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v258 = add_r(v251, splat(1u32 as u32));
				v261 = add64(splat64(v12 as u64), mul64(cat_w(v258, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v258); stj_u32(v136, R([{ let r = 0usize; vfmulq_f32_bits(v225.0[r], v250.0[r]) }]), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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

/// `categoricalBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44c1f3c872d7b720(cx: Cx, k: R<1>) {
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
		v54 = R([{ let r = 0usize; load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v48.0[r]) }]);
		v55 = add64(splat64(v5 as u64), v52);
		v57 = clt_r(v54, splat(v13 as u32));
		v58 = bic_r(v48, v57);
		v59 = bsl_r(v58, splat(v13 as u32), v54);
		v63 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v59.0[r], v48.0[r]) }]);
		{ let v: R<1> = v63; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v48.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e999f9c7c0abb47(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v19: R<1>;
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
	let mut v42: R<1>;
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
	let mut v105: R<1>;
	let mut v106: u32;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v94: u32;
	let mut v99: u32;
	let mut v131: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v503: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v306: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v307: bool;
	let mut v321: bool;
	let mut v309: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: f32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v477: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v336: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v373: R<1>;
	let mut v420: R<1>;
	let mut v375: R<1>;
	let mut v379: R<1>;
	let mut v384: R<1>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v409: R<1>;
	let mut v414: R<1>;
	let mut v418: R<1>;
	let mut v499: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v441: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v451: R<1>;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v472: u32;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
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
		v42 = R([vdupq_n_u32(0); 1]);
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
		v112 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v113 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = bsl_r(v19, { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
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
					v140 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(0u64), v119);
					v143 = v140;
					break 'b15;
				} else {
					v143 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				if ((1u32 < v69)) {
					v147 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(32u64), v119);
					v150 = v147;
					break 'b21;
				} else {
					v150 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v154 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(64u64), v119);
					v157 = v154;
					break 'b24;
				} else {
					v157 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v161 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(96u64), v119);
					v164 = v161;
					break 'b27;
				} else {
					v164 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v168 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(128u64), v119);
					v171 = v168;
					break 'b30;
				} else {
					v171 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v175 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(160u64), v119);
					v178 = v175;
					break 'b33;
				} else {
					v178 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v182 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(192u64), v119);
					v185 = v182;
					break 'b36;
				} else {
					v185 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v189 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(224u64), v119);
					v192 = v189;
					break 'b39;
				} else {
					v192 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v194 = orr_r(v143, R([{ let r = 0usize; vshlq_u32(v150.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v196 = orr_r(v157, R([{ let r = 0usize; vshlq_u32(v164.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v198 = orr_r(v171, R([{ let r = 0usize; vshlq_u32(v178.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v200 = orr_r(v185, R([{ let r = 0usize; vshlq_u32(v192.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v222 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(256u64), v119);
							v225 = v222;
							break 'b45;
						} else {
							v225 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v229 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(288u64), v119);
							v232 = v229;
							break 'b51;
						} else {
							v232 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v236 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(320u64), v119);
							v239 = v236;
							break 'b57;
						} else {
							v239 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v243 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(352u64), v119);
							v246 = v243;
							break 'b65;
						} else {
							v246 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						if ((12u32 < v69)) {
							v250 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(384u64), v119);
							v253 = v250;
							break 'b74;
						} else {
							v253 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						if ((13u32 < v69)) {
							v257 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(416u64), v119);
							v260 = v257;
							break 'b82;
						} else {
							v260 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v264 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(448u64), v119);
							v267 = v264;
							break 'b88;
						} else {
							v267 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v271 = i634efdf0ee6100ab(cx, fp.wrapping_add(27648), v128, v21.wrapping_add(480u64), v119);
							v274 = v271;
							break 'b93;
						} else {
							v274 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v276 = orr_r(v225, R([{ let r = 0usize; vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v278 = orr_r(v239, R([{ let r = 0usize; vshlq_u32(v246.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v280 = orr_r(v253, R([{ let r = 0usize; vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					v282 = orr_r(v267, R([{ let r = 0usize; vshlq_u32(v274.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					(v206, v207, v208, v209) = (v276, v278, v280, v282);
					break 'b44;
				} else {
					(v206, v207, v208, v209) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v210 = add_r(v117, splat(1u32 as u32));
			v214 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v210.0[r], v128.0[r]) }]);
			v218 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v128.0[r]) }]);
			v219 = add_r(v218, v113);
			(v284, v285, v286, v287, v288) = (v128, v219, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v289 = any(&v284);
				if v289 {
					v292 = clt_r(v285, v214);
					v293 = and_r(v284, v292);
					v294 = any(&v293);
					if v294 {
						v298 = mul64(cat_w(v285, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v300 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v285.0[r], v293.0[r]) }]);
						v301 = v300;
						(v304, v305, v306) = (v293, 0u32, v301);
						'l56: loop {
							'b64: {
								v307 = any(&v304);
								if v307 {
									'b66: {
										v321 = (v305 < v71);
										if v321 {
											v326 = bsl_r(v304, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v306.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v321 { u32::MAX } else { 0 }));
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
											v336 = R([{ let r = 0usize; vshlq_u32(v306.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]);
											v340 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v336.0[r], v331.0[r]) }]);
											v341 = add_r(v336, splat(1u32 as u32));
											v345 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v341.0[r], v331.0[r]) }]);
											v346 = and_r(v340, splat(65535u32 as u32));
											v347 = R([{ let r = 0usize; vshlq_u32(v340.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
											if v131 {
												v350 = R([{ let r = 0usize; vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v354 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v350, splat(0u32 as u32)), splat(1))), v194);
												v359 = orr_r(v354, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v350, splat(1u32 as u32)), splat(1))), v196));
												v364 = orr_r(v359, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v350, splat(2u32 as u32)), splat(1))), v198));
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v350, splat(3u32 as u32)), splat(1))), v200));
												v373 = and_r(R([{ let r = 0usize; vshlq_u32(v369.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
												v420 = v373;
												break 'b81;
											} else {
												v375 = R([{ let r = 0usize; vshlq_u32(v346.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
												v379 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(0u32 as u32)), splat(1))), v194);
												v384 = orr_r(v379, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(1u32 as u32)), splat(1))), v196));
												v389 = orr_r(v384, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(2u32 as u32)), splat(1))), v198));
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(3u32 as u32)), splat(1))), v200));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(4u32 as u32)), splat(1))), v206));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(5u32 as u32)), splat(1))), v207));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(6u32 as u32)), splat(1))), v208));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v375, splat(7u32 as u32)), splat(1))), v209));
												v418 = and_r(R([{ let r = 0usize; vshlq_u32(v414.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v346, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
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
											v432 = cne_r(orr_r(v425, and_r(v428, and_r(v427, splat(1)))), R([vdupq_n_u32(0); 1]));
											v434 = ceq_r(v347, splat(2u32 as u32));
											v435 = and_r(v331, v434);
											v436 = any(&v435);
											if v436 {
												v441 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v345, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v443 = and_r(v420, splat(0xffff));
												v444 = clt_r(v443, splat(512u32 as u32));
												v445 = v444;
												v446 = and_r(v435, v445);
												v451 = lda_u32(add64(v441, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v443.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v446);
												v457 = bsl_r(v435, and_r(v444, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v451.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v443, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v432);
												v460 = v457;
												break 'b87;
											} else {
												v460 = v432;
												break 'b87;
											}
										}
										v463 = add_r(v336, sub_r(splat(3u32 as u32), and_r(v460, splat(1))));
										v467 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v463.0[r], v331.0[r]) }]);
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
								v312 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v310.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
								v313 = and_r(v293, v312);
								v314 = f32::from_bits(2143289344u32 as u32);
								v315 = bsl_r(v313, splat(v314.to_bits()), v287);
								v316 = bsl_r(v313, splat(v314.to_bits()), v288);
								v317 = orr_r(v286, v313);
								v318 = bic_r(v293, v317);
								v319 = any(&v318);
								if v319 {
									v477 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v310, splat((1i64 as i32) as u32)));
									v479 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v285.0[r], v318.0[r]) }]);
									v480 = mul_r(splat(2u32 as u32), v477);
									v484 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v480.0[r], v318.0[r]) }]);
									v485 = R([{ let r = 0usize; vfmaq_f32_bits(v479.0[r], v484.0[r], v316.0[r]) }]);
									v486 = bsl_r(v318, v485, v316);
									v487 = add_r(v480, splat(1u32 as u32));
									v491 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v487.0[r], v318.0[r]) }]);
									v492 = R([{ let r = 0usize; vfmaq_f32_bits(v479.0[r], v491.0[r], v315.0[r]) }]);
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
	(st.add(16) as *mut R<1>).write_unaligned(v19);
	(st.add(48) as *mut u32).write_unaligned(v73);
	(st.add(64) as *mut u32).write_unaligned(v110);
	(st.add(80) as *mut R<1>).write_unaligned(v112);
	(st.add(112) as *mut R<1>).write_unaligned(v113);
	(st.add(144) as *mut R<1>).write_unaligned(v121);
	(st.add(176) as *mut R<1>).write_unaligned(v126);
	(st.add(208) as *mut R<1>).write_unaligned(v128);
	(st.add(240) as *mut bool).write_unaligned(v129);
	(st.add(256) as *mut R<1>).write_unaligned(v135);
	(st.add(288) as *mut R<1>).write_unaligned(v136);
	return 1;
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i511d407eaffa2edd(cx: Cx, st: *mut u8) -> u32 {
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
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
					v106 = (((v67.wrapping_add((((v81.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v108 = clt_r(v89, splat(v106 as u32));
					v109 = and_r(v88, v108);
					v110 = any(&v109);
					if v110 {
						v115 = add64(splat64(v76 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
						v117 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v109, v89), 12);
						v119 = bsl_r(v109, add_r(v90, v117), v90);
						v121 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v109, v89), 12);
						v123 = bsl_r(v109, add_r(v91, v121), v91);
						v125 = ld_u32((0u64.wrapping_add((v76 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v109, v89), 12);
						v127 = bsl_r(v109, add_r(v92, v125), v92);
						if v110 {
							v130 = add_r(v89, splat(v59 as u32));
							(v88, v89, v90, v91, v92) = (v109, v130, v119, v123, v127);
							continue 'l12;
						} else {
							(v95, v96, v97) = (v119, v123, v127);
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
				v100 = any(&v99);
				if v100 {
					{ let mut b = bits(&v99); if b != 0 { let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words1(v95);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let mut b = bits(&v138); if b != 0 { let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words1(v96);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let mut b = bits(&v146); if b != 0 { let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words1(v97);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			(st.add(64) as *mut u64).write_unaligned(v79);
			return 1;
		}
	}
}

/// `predictValuesForestKernel`'s region 1 (Split(514, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51e7ee9f9c64fd9d(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v73: u32;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v19: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v523: R<1>;
	let mut v528: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v557: R<1>;
	let mut v562: R<1>;
	let mut v542: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v573: u32;
	v19 = R([vdupq_n_u32(u32::MAX); 1]);
	v32 = (*cx.argv.add(12) as *const u64).read_unaligned();
	v33 = (*cx.argv.add(13) as *const u64).read_unaligned();
	v73 = (st.add(320) as *const u32).read_unaligned();
	v110 = (st.add(336) as *const u32).read_unaligned();
	v112 = (st.add(352) as *const R<1>).read_unaligned();
	v113 = (st.add(384) as *const R<1>).read_unaligned();
	v121 = (st.add(416) as *const R<1>).read_unaligned();
	v126 = (st.add(448) as *const R<1>).read_unaligned();
	v127 = (st.add(480) as *const R<1>).read_unaligned();
	v128 = (st.add(512) as *const bool).read_unaligned();
	v134 = (st.add(528) as *const R<1>).read_unaligned();
	v135 = (st.add(560) as *const R<1>).read_unaligned();
	if ((v73 == 1u32)) {
		if v128 {
			v523 = mul_r(splat(2u32 as u32), v121);
			{ let i = words1(v523); stj_u32(v127, v134, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v528 = add_r(v523, splat(1u32 as u32));
			{ let i = words1(v528); stj_u32(v127, v135, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
							v546 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v542.0[r], v520.0[r]) }]);
							v547 = R([{ let r = 0usize; vfaddq_f32_bits(v538.0[r], v546.0[r]) }]);
							v548 = add_r(v542, splat(1u32 as u32));
							v552 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v548.0[r], v520.0[r]) }]);
							v553 = R([{ let r = 0usize; vfaddq_f32_bits(v539.0[r], v552.0[r]) }]);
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
			{ let i = words1(v557); stj_u32(v520, v555, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v562 = add_r(v557, splat(1u32 as u32));
			{ let i = words1(v562); stj_u32(v520, v556, |j| ((0u64.wrapping_add((v32 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `fixupBucketsBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i535aa0a0c5961730(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v63: R<1>;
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
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: u32;
	let mut v131: u64;
	let mut v133: u16;
	let mut v134: u32;
	let mut v136: u16;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v149: R<2>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v159: i32;
	let mut v160: i32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v166: i32;
	let mut v167: i32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: i32;
	let mut v174: i32;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v211: u64;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v233: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
					v105 = bic_r(v1, v104);
					v106 = any(&v105);
					if v106 {
						v108 = v77.wrapping_mul(v30);
						v112 = v8.wrapping_add((((v108.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
						v113 = (v108 as u64);
						v115 = v9.wrapping_add(v113.wrapping_mul(12u64));
						v119 = v10.wrapping_add((((v108.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
						v120 = v113.wrapping_mul(2u64);
						v121 = v5.wrapping_add(v120);
						v122 = v6.wrapping_add(v120);
						v123 = R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
						v124 = R([{ let r = 0usize; vshlq_u32(v123.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]);
						v126 = R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v123, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]);
						if v106 {
							if ((v64 < v96)) {
								v129 = v64;
								'l27: loop {
									'b30: {
										v131 = ((v129 as u64)).wrapping_mul(2u64);
										v133 = (((v121.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v134 = (v133 as u32);
										v136 = (((v122.wrapping_add(v131) as u64)) as *const u16).read_unaligned();
										v137 = (v136 as u32);
										v139 = ceq_r(v63, splat(0u32 as u32));
										v140 = and_r(v105, v139);
										v141 = any(&v140);
										if v141 {
											v149 = fla((fp as u64).wrapping_add(14848), 12);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), [(v115.wrapping_add((((v133 as u64)).wrapping_mul(12u64))) as u64); 8], &v140, 12);
											v156 = v115.wrapping_add((((v136 as u64)).wrapping_mul(12u64)));
											v157 = v156.wrapping_add(0u64);
											v158 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
											v159 = (((fp as u64).wrapping_add(14848).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v160 = (((v157 as u64)) as *const i32).read_unaligned();
											(((v157 as u64)) as *mut i32).write_unaligned(v160.wrapping_sub(v159));
											v163 = v156.wrapping_add(4u64);
											v164 = fla((fp as u64).wrapping_add(14852), 12);
											v165 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
											v166 = (((fp as u64).wrapping_add(14852).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v167 = (((v163 as u64)) as *const i32).read_unaligned();
											(((v163 as u64)) as *mut i32).write_unaligned(v167.wrapping_sub(v166));
											v170 = v156.wrapping_add(8u64);
											v171 = fla((fp as u64).wrapping_add(14856), 12);
											v172 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v173 = (((fp as u64).wrapping_add(14856).wrapping_add(first(&v140) as u64 * 12)) as *const i32).read_unaligned();
											v174 = (((v170 as u64)) as *const i32).read_unaligned();
											(((v170 as u64)) as *mut i32).write_unaligned(v174.wrapping_sub(v173));
											break 'b30;
										} else {
											break 'b30;
										}
									}
									'b35: {
										v179 = v134.wrapping_mul(v32);
										v180 = add_r(splat(v179 as u32), v124);
										v184 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v119 as u64))) as *const u32, v180.0[r], v105.0[r]) }]);
										v187 = ceq_r(and_r(v184, v126), splat(0u32 as u32));
										v188 = and_r(v105, v187);
										v189 = bic_r(v105, v188);
										v190 = bic_r(v189, v104);
										v191 = any(&v190);
										if v191 {
											v193 = fla((fp as u64).wrapping_add(14848), 12);
											v195 = add_r(splat(v134.wrapping_mul(v102) as u32), v63);
											cpy(at((fp as u64).wrapping_add(14848), iota(0), 12), at(0u64.wrapping_add((v112 as u64)), v195, 12), &v190, 12);
											v200 = fla((fp as u64).wrapping_add(14856), 12);
											v201 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
											v203 = cne_r(v201, splat((0i64 as i32) as u32));
											v204 = and_r(v190, v203);
											v205 = any(&v204);
											if v205 {
												v211 = v112.wrapping_add((((v137.wrapping_mul(v102) as u64)).wrapping_mul(12u64)));
												v214 = add64(splat64(v211 as u64), mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(12u64 as u64)));
												v215 = add64(v214, splat64(0u64 as u64));
												v216 = ld_u32(((fp as u64).wrapping_add(14848)) as *const u8, iota(0), 12);
												v217 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v217, v216), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(0u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v220 = add64(v214, splat64(4u64 as u64));
												v221 = fla((fp as u64).wrapping_add(14852), 12);
												v222 = ld_u32(((fp as u64).wrapping_add(14852)) as *const u8, iota(0), 12);
												v223 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v223, v222), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(4u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												v226 = add64(v214, splat64(8u64 as u64));
												v227 = ld_u32(((fp as u64).wrapping_add(14856)) as *const u8, iota(0), 12);
												v228 = ld_u32((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v204, v63), 12);
												stj_u32(v204, sub_r(v228, v227), |j| ((0u64.wrapping_add((v211 as u64)).wrapping_add(8u64)).wrapping_add(((((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64)) as u32).wrapping_add(j as u32 * 1) as u64) * 12)) as *mut u8);
												break 'b35;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									}
									if v106 {
										v233 = v129.wrapping_add(v76);
										if v106 {
											if ((v233 < v96)) {
												v129 = v233;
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

/// `predictForestKernel`'s region 1 (Split(635, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d4b16df10a6b1c(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v13: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v644: R<1>;
	let mut v649: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v678: R<1>;
	let mut v683: R<1>;
	let mut v663: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v694: u32;
	v13 = R([vdupq_n_u32(u32::MAX); 1]);
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v66 = (st.add(320) as *const u32).read_unaligned();
	v105 = (st.add(336) as *const u32).read_unaligned();
	v107 = (st.add(352) as *const R<1>).read_unaligned();
	v108 = (st.add(384) as *const R<1>).read_unaligned();
	v116 = (st.add(416) as *const R<1>).read_unaligned();
	v117 = (st.add(448) as *const R<1>).read_unaligned();
	v118 = (st.add(480) as *const R<1>).read_unaligned();
	v119 = (st.add(512) as *const bool).read_unaligned();
	v125 = (st.add(528) as *const R<1>).read_unaligned();
	v126 = (st.add(560) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v119 {
			v644 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v644); stj_u32(v118, v125, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v649 = add_r(v644, splat(1u32 as u32));
			{ let i = words1(v649); stj_u32(v118, v126, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v641 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v642 = any(&v641);
		if v642 {
			'b11: {
				if v642 {
					if ((0u32 < v66)) {
						(v658, v659, v660) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v663 = mul_r(splat(2u32 as u32), add_r(splat(v658.wrapping_mul(v105) as u32), v107));
							v667 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v663.0[r], v641.0[r]) }]);
							v668 = R([{ let r = 0usize; vfaddq_f32_bits(v659.0[r], v667.0[r]) }]);
							v669 = add_r(v663, splat(1u32 as u32));
							v673 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v669.0[r], v641.0[r]) }]);
							v674 = R([{ let r = 0usize; vfaddq_f32_bits(v660.0[r], v673.0[r]) }]);
							if v642 {
								v694 = v658.wrapping_add(1u32);
								if v642 {
									if ((v694 < v66)) {
										(v658, v659, v660) = (v694, v668, v674);
										continue 'l12;
									} else {
										(v676, v677) = (v668, v674);
										break 'b11;
									}
								} else {
									(v676, v677) = (v668, v674);
									break 'b11;
								}
							} else {
								(v676, v677) = (v668, v674);
								break 'b11;
							}
						}
					} else {
						(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v676, v677) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v678 = mul_r(splat(2u32 as u32), v116);
			{ let i = words1(v678); stj_u32(v641, v676, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v683 = add_r(v678, splat(1u32 as u32));
			{ let i = words1(v683); stj_u32(v641, v677, |j| ((0u64.wrapping_add((v23 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(156, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55d6da6d24e78a23(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i60d3b343a31635cb(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i804880db10c97d84(cx, k, st),
		1 => i55d6da6d24e78a23(cx, k, st),
		_ => 4294967295,
	}
}

