//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `decompressRowsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e0ca71d85d735b2(cx: Cx) {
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
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v106: u64;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v164: i64;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v197: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v225: u64;
	let mut v226: i32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v263: R<1>;
	let mut v278: R<1>;
	let mut v284: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v267: u64;
	let mut v271: R<1>;
	let mut v273: f32;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v94 = fla((cx.fp as u64).wrapping_add(12288), 4);
		{ let v: R<1> = splat(v93 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(12288)) as *mut u32).add(8 * r), v.0[r]); } }
		v96 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
		v97 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v97 >= 64u32)) {
			v100 = ((-1i64 as i32) as u64);
			v108 = v100;
			break 'b15;
		} else {
			v102 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
			v103 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v106 = 1u64.wrapping_shl(((v103 as u64)) as u32).wrapping_sub(1u64);
			v108 = v106;
			break 'b15;
		}
	}
	'b18: {
		v109 = (v38 as u32);
		{ let v: R<1> = splat(v109 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(12288)) as *mut u32).add(8 * r), v.0[r]); } }
		v111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
		v112 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v122 = v115;
			break 'b18;
		} else {
			v117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
			v118 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v120 = 1u32.wrapping_shl(v118 as u32).wrapping_sub(1u32);
			v122 = v120;
			break 'b18;
		}
	}
	'b21: {
		{ let v: R<1> = splat(((v36 as u32)) as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(12288)) as *mut u32).add(8 * r), v.0[r]); } }
		v125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
		v126 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v126 >= 32u32)) {
			v129 = ((-1i64 as i32) as u32);
			v136 = v129;
			break 'b21;
		} else {
			v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
			v132 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v134 = 1u32.wrapping_shl(v132 as u32).wrapping_sub(1u32);
			v136 = v134;
			break 'b21;
		}
	}
	v138 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v140, v141, v142, v143, v144, v145, v146, v147) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v148 = any(&v140);
		if v148 {
			v151 = clt_r(v141, splat(v40 as u32));
			v152 = and_r(v140, v151);
			v153 = any(&v152);
			if v153 {
				'b29: {
					{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = v141; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
					v157 = fla((cx.fp as u64).wrapping_add(12800), 4);
					{ let p = ((cx.fp as u64).wrapping_add(12800)) as *mut u32; let v: R<1> = splat(v34 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
					v159 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
					v160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(8 * r))));
					v161 = (((cx.fp as u64).wrapping_add(12800).wrapping_add(first(&v152) as u64 * 4)) as *const u32).read_unaligned();
					v162 = fla((cx.fp as u64).wrapping_add(17920), 4);
					{ let p = ((cx.fp as u64).wrapping_add(17920)) as *mut u32; let v: R<1> = v159; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
					v164 = (v93 as i64);
					v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17920)) as *const u32).add(8 * r))));
					v167 = mul64(splat64(v164 as u64), cat_w(v165, R([vdupq_n_u32(0); 1])));
					v169 = lo::<1, 2>(sar64(v167, ((6i64 as i64) as u32) % 64));
					v173 = lo::<1, 2>(sub64(v167, cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1]))));
					v175 = cge_r(v169, splat(v161 as u32));
					v176 = and_r(v152, v175);
					v177 = bic_r(v152, v176);
					v178 = any(&v177);
					if v178 {
						v182 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v173));
						v183 = sub_r(splat(v93 as u32), v182);
						v187 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v177, v169), 8);
						v189 = shrv64(v187, and_r(lo::<1, 2>(cat_w(v173, R([vdupq_n_u32(0); 1]))), splat(63)));
						v191 = cgt_r(v183, splat(0u32 as u32));
						v192 = and_r(v177, v191);
						v193 = add_r(v169, splat(1u32 as u32));
						v197 = ld_u64(base_on(&v192, 0u64.wrapping_add((v9 as u64))), ix_on(v192, v193), 8);
						v203 = bsl_w(v177, and_r(bsl_w(v192, orr_r(v189, shlv64(v197, and_r(lo::<1, 2>(cat_w(v182, R([vdupq_n_u32(0); 1]))), splat(63)))), v189), splat64(v108 as u64)), splat64(0u64 as u64));
						v206 = v203;
						break 'b29;
					} else {
						v206 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v109 == 0u32)) {
						v209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
						v210 = cat_w(v209, R([vdupq_n_u32(0); 1]));
						v215 = v210;
						break 'b32;
					} else {
						v213 = and_r(v206, splat64(((v122 as u64)) as u64));
						v215 = v213;
						break 'b32;
					}
				}
				'b35: {
					v217 = bsl_r(v152, (lo::<1, 2>(v215)), v142);
					v218 = (v38 as u64);
					v219 = shr64(v206, (v218 as u32) % 64);
					v222 = lo::<1, 2>(and_r(v219, splat64(((v136 as u64)) as u64)));
					v223 = (v42 as u32);
					{ let p = ((cx.fp as u64).wrapping_add(17920)) as *mut u32; let v: R<1> = splat(v44.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
					v225 = (v10 as u64);
					v226 = (v223 as i32);
					if ((v226 == (0i64 as i32))) {
						v229 = { let w0 = words1(v222); regs1(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) };
						v230 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17920)) as *const u32).add(8 * r))));
						v231 = R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v229.0[r], v230.0[r])));
						v235 = v231;
						break 'b35;
					} else {
						if ((v226 == (2i64 as i32))) {
							v263 = v222;
							v235 = v263;
							break 'b35;
						} else {
							if ((v226 == (1i64 as i32))) {
								v267 = (v225 as u64);
								v271 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v267 as u64))) as *const u32, v222.0[r], v152.0[r])));
								v235 = v271;
								break 'b35;
							} else {
								v273 = f32::from_bits(2139095040u32 as u32);
								v235 = splat(v273.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v236 = bsl_r(v152, v235, v143);
					v239 = bsl_r(v152, ne64(and_r(v206, splat64(v138 as u64)), splat64(0u64 as u64)), v144);
					v240 = fla((cx.fp as u64).wrapping_add(16896), 12);
					{ let i = words1(iota(0)); stj_u32(v152, v217, |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v152, v236, |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v152, and_r(v239, splat(1)), |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
					v247 = fla((cx.fp as u64).wrapping_add(11008), 12);
					cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(16896), &v152, 12);
					v250 = ld_u32(((cx.fp as u64).wrapping_add(11008).wrapping_add(0u64)) as *const u8, iota(0), 12);
					v252 = ld_u32(((cx.fp as u64).wrapping_add(11008).wrapping_add(4u64)) as *const u8, iota(0), 12);
					v254 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(11008).wrapping_add(8u64)) as *const u8, iota(0), 12), R([vdupq_n_u32(0); 1]));
					v255 = bsl_r(v152, v250, v145);
					v256 = bsl_r(v152, v252, v146);
					v257 = bsl_r(v152, v254, v147);
					if ((v46 != 0u32)) {
						v278 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v255.0[r], v152.0[r])));
						v284 = v278;
						break 'b42;
					} else {
						v280 = v257;
						v281 = bic_r(v152, v280);
						v282 = bsl_r(v281, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v284 = v282;
						break 'b42;
					}
				}
				v285 = mul_r(splat(2u32 as u32), v141);
				v288 = add64(splat64(v12 as u64), mul64(cat_w(v285, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = ({ let w0 = words1(v256); regs1(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
				{ let p = ((cx.fp as u64).wrapping_add(12800)) as *mut u32; let v: R<1> = v256; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
				v292 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(8 * r))));
				v293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(8 * r))));
				v294 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v292.0[r], v284.0[r], v293.0[r])));
				{ let i = words1(v285); stj_u32(v152, v294, |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v296 = add_r(v285, splat(1u32 as u32));
				v299 = add64(splat64(v12 as u64), mul64(cat_w(v296, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v296); stj_u32(v152, R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v256.0[r], v284.0[r]))), |j| ((0u64.wrapping_add((v12 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if v153 {
					v303 = add_r(v141, splat(v88 as u32));
					(v140, v141, v142, v143, v144, v145, v146, v147) = (v152, v303, v217, v236, v239, v255, v256, v257);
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

/// `extract16BitRange32`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia065aa538cd19f09(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u16;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(a1, a2);
		v14 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-5))));
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = a1;
		v22 = { let w0 = words1(v17); let w1 = words1(and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); regs1(core::array::from_fn(|j| ((((w0[j] as i32)).min(((w1[j] as i32)))) as u32))) };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(v17, v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v30.0[r])));
			v38 = v23;
			v40 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v14.0[r], v31.0[r])));
			v58 = v23;
			v60 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31)))))));
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v70.0[r], v31.0[r])));
			v75 = v26;
			v76 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32)))));
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v76, bsl_r(v79, sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31))))))), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `rootWeightsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia98b47137a0be742(cx: Cx, st: *mut u8) -> u32 {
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
					{ let a = [(v79.wrapping_add(0u64) as u64); 8]; let xs = words1(v95); let ys = [0; 8]; let b = bits(&v99); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v138 = cne_r(v96, splat((0i64 as i32) as u32));
				v139 = any(&v138);
				if v139 {
					{ let a = [(v79.wrapping_add(4u64) as u64); 8]; let xs = words1(v96); let ys = [0; 8]; let b = bits(&v138); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v146 = cne_r(v97, splat((0i64 as i32) as u32));
				v147 = any(&v146);
				if v147 {
					{ let a = [(v79.wrapping_add(8u64) as u64); 8]; let xs = words1(v97); let ys = [0; 8]; let b = bits(&v146); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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

/// `clearBucketsBatchKernel`'s region 3 (Split(197, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa854640e4fd2efe(cx: Cx, st: *mut u8) -> u32 {
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v0: R<1>;
	let mut v198: u32;
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v31 = (st.add(368) as *const u32).read_unaligned();
	v75 = (st.add(384) as *const u32).read_unaligned();
	v109 = (st.add(400) as *const u32).read_unaligned();
	v115 = (st.add(416) as *const u32).read_unaligned();
	v116 = (st.add(432) as *const u64).read_unaligned();
	v128 = (st.add(448) as *const u64).read_unaligned();
	v131 = (st.add(464) as *const u64).read_unaligned();
	v135 = (st.add(480) as *const u64).read_unaligned();
	v137 = (st.add(496) as *const u64).read_unaligned();
	v139 = (st.add(512) as *const R<1>).read_unaligned();
	v141 = (st.add(544) as *const R<1>).read_unaligned();
	v144 = (st.add(576) as *const u32).read_unaligned();
	v198 = v144.wrapping_add(v75);
	if ((v198 < v109)) {
		v144 = v198;
		(st.add(368) as *mut u32).write_unaligned(v31);
		(st.add(384) as *mut u32).write_unaligned(v75);
		(st.add(400) as *mut u32).write_unaligned(v109);
		(st.add(416) as *mut u32).write_unaligned(v115);
		(st.add(432) as *mut u64).write_unaligned(v116);
		(st.add(448) as *mut u64).write_unaligned(v128);
		(st.add(464) as *mut u64).write_unaligned(v131);
		(st.add(480) as *mut u64).write_unaligned(v135);
		(st.add(496) as *mut u64).write_unaligned(v137);
		(st.add(512) as *mut R<1>).write_unaligned(v139);
		(st.add(544) as *mut R<1>).write_unaligned(v141);
		(st.add(576) as *mut u32).write_unaligned(v144);
		return 1;
	} else {
		return 4294967295;
	}
}

/// `packBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab0caa949ea2eaa5(cx: Cx, k: R<1>) {
	let mut v3: R<1>;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v13: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v40: u32;
	let mut v45: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v78: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v104: u32;
	'b5: {
		v3 = k;
		v4 = (*cx.argv.add(0) as u64);
		v5 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(4) as *const u32).read_unaligned();
		v13 = R([vdupq_n_u32(0); 1]);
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
	v53 = and_r(v3, v52);
	v54 = bic_r(v3, v53);
	v55 = any(&v54);
	if v55 {
		'b15: {
			v57 = mul_r(splat(32u32 as u32), v50);
			v58 = bsl_r(v54, { let w0 = words1(v57); let w1 = words1(splat(v17 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			if v55 {
				(v61, v62, v63, v64) = (v54, 0u32, v13, splat(0u32 as u32));
				'l14: loop {
					'b20: {
						v65 = add_r(v58, splat(v62 as u32));
						v66 = cge_r(v65, splat(v15 as u32));
						v67 = mul_r(v65, splat(v17 as u32));
						v71 = orr_r(v66, cge_r(v67, add_r(v57, splat(32u32 as u32))));
						v72 = and_r(v61, v71);
						v73 = orr_r(v63, v72);
						v74 = bic_r(v61, v73);
						v75 = bic_r(v74, v53);
						v76 = any(&v75);
						if v76 {
							v82 = v67;
							v84 = sub_r(v82, v57);
							v88 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v5 as u64))) as *const u32, v65.0[r], v75.0[r])));
							v90 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v84.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v91 = bic_r(v75, v90);
							v93 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v88.0[r], vreinterpretq_s32_u32(vandq_u32(v84.0[r], vdupq_n_u32(31))))));
							v99 = bsl_r(v75, orr_r(v64, bsl_r(v91, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v88.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v84).0[r], vdupq_n_u32(31))))))), v93)), v64);
							v102 = v99;
							break 'b20;
						} else {
							v102 = v64;
							break 'b20;
						}
					}
					if v76 {
						v104 = v62.wrapping_add(1u32);
						if v76 {
							if ((v104 < 34u32)) {
								(v61, v62, v63, v64) = (v75, v104, v73, v102);
								continue 'l14;
							} else {
								v78 = v102;
								break 'b15;
							}
						} else {
							v78 = v102;
							break 'b15;
						}
					} else {
						v78 = v102;
						break 'b15;
					}
				}
			} else {
				v78 = splat(0u32 as u32);
				break 'b15;
			}
		}
		if v55 {
			{ let v: R<1> = v78; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v54.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5447e8cd2976366(cx: Cx, k: R<1>) {
	let mut v5: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v124: u32;
	'b5: {
		v5 = k;
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 1]);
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
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b16: {
			v64 = bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v66 = mul_r(bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v71 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v66.0[r], v61.0[r])));
			v73 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v66.0[r], v61.0[r])));
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = bsl_r(v76, { let w0 = words1(v80); let w1 = words1(v71); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
				if v77 {
					(v86, v87, v88, v89) = (v76, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v90 = add_r(v81, splat(v87 as u32));
							v91 = cge_r(v90, splat(v21 as u32));
							v92 = mul_r(v90, v71);
							v96 = orr_r(v91, cge_r(v92, add_r(v80, splat(32u32 as u32))));
							v97 = and_r(v86, v96);
							v98 = orr_r(v88, v97);
							v99 = bic_r(v86, v98);
							v100 = bic_r(v99, v60);
							v101 = any(&v100);
							if v101 {
								v105 = v92;
								v107 = sub_r(v105, v80);
								v108 = i766b3c50382d5e17(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v100, v69, v8, v9, v10, v11, v90);
								v110 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v111 = bic_r(v100, v110);
								v113 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31))))));
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v107).0[r], vdupq_n_u32(31))))))), v113)), v89);
								v122 = v119;
								break 'b22;
							} else {
								v122 = v89;
								break 'b22;
							}
						}
						if v101 {
							v124 = v87.wrapping_add(1u32);
							if v101 {
								if ((v124 < 34u32)) {
									(v86, v87, v88, v89) = (v100, v124, v98, v122);
									continue 'l17;
								} else {
									v84 = v122;
									break 'b16;
								}
							} else {
								v84 = v122;
								break 'b16;
							}
						} else {
							v84 = v122;
							break 'b16;
						}
					}
				} else {
					v84 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v62 {
			{ let v: R<1> = v84; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `predictForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib99e8494ae43e21c(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i2018f370b7e5c2f4(cx, st),
		1 => i54940ea7077d7888(cx, st),
		_ => 4294967295,
	}
}

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9ac923d9d546a8b(cx: Cx) {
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
		v53 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v47.0[r])));
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v58.0[r], v47.0[r])));
		{ let v: R<1> = v62; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(8 * r), v.0[r], v47.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc8d03438c350130(cx: Cx, st: *mut u8) -> u32 {
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v0: R<1>;
	let mut v62: R<1>;
	let mut v148: u16;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v158: u64;
	let mut v165: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v31 = (st.add(368) as *const u32).read_unaligned();
	v75 = (st.add(384) as *const u32).read_unaligned();
	v109 = (st.add(400) as *const u32).read_unaligned();
	v115 = (st.add(416) as *const u32).read_unaligned();
	v116 = (st.add(432) as *const u64).read_unaligned();
	v128 = (st.add(448) as *const u64).read_unaligned();
	v131 = (st.add(464) as *const u64).read_unaligned();
	v135 = (st.add(480) as *const u64).read_unaligned();
	v137 = (st.add(496) as *const u64).read_unaligned();
	v139 = (st.add(512) as *const R<1>).read_unaligned();
	v141 = (st.add(544) as *const R<1>).read_unaligned();
	v144 = (st.add(576) as *const u32).read_unaligned();
	'b3: {
		v148 = (((v137.wrapping_add((((v144 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
		v149 = (v148 as u32);
		v151 = ceq_r(v62, splat(0u32 as u32));
		v152 = any(&v151);
		if v152 {
			v158 = v131.wrapping_add((((v148 as u64)).wrapping_mul(12u64)));
			core::ptr::copy((v116 as u64) as *const u8, (v158 as u64) as *mut u8, 12);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v165 = v135.wrapping_add((((v149.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
		v166 = clt_r(v62, splat(v115 as u32));
		v167 = v166;
		v170 = add64(splat64(v165 as u64), mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v171 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v165 as u64))) as *const u32, v139.0[r], v167.0[r])));
		v174 = and_r(v166, cne_r(and_r(v171, v141), splat(0u32 as u32)));
		v175 = v174;
		v176 = any(&v175);
		if v176 {
			v179 = add_r(splat(v149.wrapping_mul(v115) as u32), v62);
			cpy(at(0u64.wrapping_add((v128 as u64)), v179, 12), [(v116 as u64); 8], &v175, 12);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	(st.add(368) as *mut u32).write_unaligned(v31);
	(st.add(384) as *mut u32).write_unaligned(v75);
	(st.add(400) as *mut u32).write_unaligned(v109);
	(st.add(416) as *mut u32).write_unaligned(v115);
	(st.add(432) as *mut u64).write_unaligned(v116);
	(st.add(448) as *mut u64).write_unaligned(v128);
	(st.add(464) as *mut u64).write_unaligned(v131);
	(st.add(480) as *mut u64).write_unaligned(v135);
	(st.add(496) as *mut u64).write_unaligned(v137);
	(st.add(512) as *mut R<1>).write_unaligned(v139);
	(st.add(544) as *mut R<1>).write_unaligned(v141);
	(st.add(576) as *mut u32).write_unaligned(v144);
	(st.add(592) as *mut R<2>).write_unaligned(v170);
	(st.add(656) as *mut R<1>).write_unaligned(v174);
	return 2;
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5cc67a67122ad99(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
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
	let mut v26: u32;
	let mut v33: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v122: bool;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v636: R<1>;
	let mut v402: bool;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: u32;
	let mut v419: R<1>;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v420: bool;
	let mut v434: bool;
	let mut v422: R<1>;
	let mut v197: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: f32;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v206: R<2>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v606: R<1>;
	let mut v607: R<2>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v212: u64;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v447: R<2>;
	let mut v452: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v471: R<1>;
	let mut v476: R<1>;
	let mut v481: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v493: R<1>;
	let mut v632: R<1>;
	let mut v227: u64;
	let mut v229: u32;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: bool;
	let mut v511: R<1>;
	let mut v515: R<1>;
	let mut v520: R<1>;
	let mut v525: R<1>;
	let mut v530: R<1>;
	let mut v535: R<1>;
	let mut v540: R<1>;
	let mut v545: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v559: R<2>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v579: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v241: u64;
	let mut v243: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v601: u32;
	let mut v255: u64;
	let mut v257: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v281: u64;
	let mut v283: u32;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v323: u64;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v373: R<1>;
	let mut v379: u64;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v393: R<1>;
	let mut v395: R<1>;
	'b5: {
		v13 = k;
		v14 = (*cx.argv.add(0) as u64);
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u32).read_unaligned();
		v33 = R([vdupq_n_u32(0); 1]);
		v58 = (((v14 as u64)) as *const u32).read_unaligned();
		v60 = (((v14.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v14.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v75 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v71 >= v75)) {
				return 4294967295;
			} else {
				v80 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v85 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v80 >= v85)) {
					return 4294967295;
				} else {
					v89 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v94 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v89 >= v94)) {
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
		v99 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v100 = iota(cx.lid0);
		v101 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v102 = and_r(v100, splat(0xffff));
		v105 = ((((v101 as u16)) as u32)).checked_div(v66).unwrap_or(0);
		v106 = v102;
		v107 = bsl_r(v13, { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v108 = bsl_r(v13, { let w0 = words1(v106); let w1 = words1(splat(v105 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = bsl_r(v13, { let w0 = words1(v110); let w1 = words1(splat(v111 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = and_r(v13, v118);
		v120 = any(&v119);
		if v120 {
			'b17: {
				v122 = (v62 <= 8u32);
				v123 = (v62 <= 16u32);
				if v123 {
					'b20: {
						if ((0u32 < v62)) {
							v155 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v157 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v159 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v155, ((v157 as u16)), v114);
							v160 = v159;
							v163 = v160;
							break 'b20;
						} else {
							v163 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v169 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v171 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v173 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v169, ((v171 as u16)), v114);
							v174 = v173;
							v177 = v174;
							break 'b27;
						} else {
							v177 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v183 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v185 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v187 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v183, ((v185 as u16)), v114);
							v188 = v187;
							v191 = v188;
							break 'b33;
						} else {
							v191 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v197 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v199 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v201 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v197, ((v199 as u16)), v114);
							v202 = v201;
							v205 = v202;
							break 'b41;
						} else {
							v205 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						v206 = fla((cx.fp as u64).wrapping_add(19968), 4);
						if ((4u32 < v62)) {
							v212 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v214 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v216 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v212, ((v214 as u16)), v114);
							v217 = v216;
							v220 = v217;
							break 'b50;
						} else {
							v220 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = v220; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v119.0[r], v.0[r], o)); } }
						if ((5u32 < v62)) {
							v227 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v229 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v231 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v227, ((v229 as u16)), v114);
							v232 = v231;
							v235 = v232;
							break 'b60;
						} else {
							v235 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v241 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v243 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v245 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v241, ((v243 as u16)), v114);
							v246 = v245;
							v249 = v246;
							break 'b66;
						} else {
							v249 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v255 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v257 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v259 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v255, ((v257 as u16)), v114);
							v260 = v259;
							v263 = v260;
							break 'b71;
						} else {
							v263 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v265 = orr_r(v163, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v267 = orr_r(v191, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v205.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v268 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(8 * r))));
					v270 = orr_r(v268, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v272 = orr_r(v249, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v263.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					if ((!v122)) {
						'b76: {
							if ((8u32 < v62)) {
								v281 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v283 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v285 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v281, ((v283 as u16)), v114);
								v286 = v285;
								v289 = v286;
								break 'b76;
							} else {
								v289 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v295 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v297 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v299 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v295, ((v297 as u16)), v114);
								v300 = v299;
								v303 = v300;
								break 'b79;
							} else {
								v303 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v309 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v311 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v313 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v309, ((v311 as u16)), v114);
								v314 = v313;
								v317 = v314;
								break 'b82;
							} else {
								v317 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v323 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v325 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v327 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v323, ((v325 as u16)), v114);
								v328 = v327;
								v331 = v328;
								break 'b85;
							} else {
								v331 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v337 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v339 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v341 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v337, ((v339 as u16)), v114);
								v342 = v341;
								v345 = v342;
								break 'b88;
							} else {
								v345 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v351 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v353 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v355 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v351, ((v353 as u16)), v114);
								v356 = v355;
								v359 = v356;
								break 'b91;
							} else {
								v359 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v365 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v367 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v369 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v365, ((v367 as u16)), v114);
								v370 = v369;
								v373 = v370;
								break 'b94;
							} else {
								v373 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v379 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v381 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v383 = i24013a6d9f89e9df(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v119, v379, ((v381 as u16)), v114);
								v384 = v383;
								v387 = v384;
								break 'b97;
							} else {
								v387 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v389 = orr_r(v289, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v303.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v391 = orr_r(v317, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v331.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v393 = orr_r(v345, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v359.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						v395 = orr_r(v373, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v265, v267, v270, v272, v389, v391, v393, v395);
						break 'b17;
					} else {
						(v133, v134, v135, v136, v137, v138, v139, v140) = (v265, v267, v270, v272, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v133, v134, v135, v136, v137, v138, v139, v140) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v141 = add_r(v112, splat(1u32 as u32));
			v145 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v141.0[r], v119.0[r])));
			v149 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v19 as u64))) as *const u32, v112.0[r], v119.0[r])));
			v150 = add_r(v149, v108);
			(v397, v398, v399, v400, v401) = (v119, v150, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v402 = any(&v397);
				if v402 {
					v405 = clt_r(v398, v145);
					v406 = and_r(v397, v405);
					v407 = any(&v406);
					if v407 {
						v411 = mul64(cat_w(v398, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v413 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v20 as u64))) as *const u32, v398.0[r], v406.0[r])));
						v414 = v413;
						(v417, v418, v419) = (v406, 0u32, v414);
						'l32: loop {
							'b40: {
								v420 = any(&v417);
								if v420 {
									'b42: {
										v434 = (v418 < v64);
										if v434 {
											v439 = bsl_r(v417, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v434 { u32::MAX } else { 0 }));
											v442 = v439;
											break 'b42;
										} else {
											v442 = splat(if v434 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v443 = v442;
									v444 = and_r(v417, v443);
									v445 = any(&v444);
									if v445 {
										'b57: {
											v447 = fla((cx.fp as u64).wrapping_add(19968), 4);
											{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v419.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v444.0[r], v.0[r], o)); } }
											v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(8 * r))));
											v456 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v452.0[r], v444.0[r])));
											v457 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(8 * r))));
											v458 = add_r(v457, splat(1u32 as u32));
											v462 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v458.0[r], v444.0[r])));
											v463 = and_r(v456, splat(65535u32 as u32));
											v464 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v122 {
												v467 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v471 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(0u32 as u32)), splat(1))), v133);
												v476 = orr_r(v471, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(1u32 as u32)), splat(1))), v134));
												v481 = orr_r(v476, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(2u32 as u32)), splat(1))), v135));
												v486 = orr_r(v481, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v467, splat(3u32 as u32)), splat(1))), v136));
												v490 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v486.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v463, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v493 = v490;
												break 'b57;
											} else {
												if v123 {
													v511 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v463.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
													v515 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(0u32 as u32)), splat(1))), v133);
													v520 = orr_r(v515, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(1u32 as u32)), splat(1))), v134));
													v525 = orr_r(v520, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(2u32 as u32)), splat(1))), v135));
													v530 = orr_r(v525, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(3u32 as u32)), splat(1))), v136));
													v535 = orr_r(v530, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(4u32 as u32)), splat(1))), v137));
													v540 = orr_r(v535, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(5u32 as u32)), splat(1))), v138));
													v545 = orr_r(v540, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(6u32 as u32)), splat(1))), v139));
													v550 = orr_r(v545, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v511, splat(7u32 as u32)), splat(1))), v140));
													v554 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v550.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v463, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
													v493 = v554;
													break 'b57;
												} else {
													v559 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v463, splat(v68 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v563 = i7c7c91fcf00140ea(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v444, v559, and_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v456.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(0xffff)), v114);
													v564 = v563;
													v493 = v564;
													break 'b57;
												}
											}
										}
										'b65: {
											v494 = ceq_r(v464, splat(1u32 as u32));
											v495 = clt_r(v493, v462);
											v496 = and_r(v494, splat(1));
											v498 = and_r(v496, and_r(v495, splat(1)));
											v499 = ceq_r(v464, splat(0u32 as u32));
											v500 = ceq_r(v493, v462);
											v501 = and_r(v499, splat(1));
											v505 = cne_r(orr_r(v498, and_r(v501, and_r(v500, splat(1)))), R([vdupq_n_u32(0); 1]));
											v507 = ceq_r(v464, splat(2u32 as u32));
											v508 = and_r(v444, v507);
											v509 = any(&v508);
											if v509 {
												v569 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v462, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v571 = and_r(v493, splat(0xffff));
												v572 = clt_r(v571, splat(512u32 as u32));
												v573 = v572;
												v574 = and_r(v508, v573);
												v579 = lda_u32(add64(v569, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v571.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v574);
												v585 = bsl_r(v508, and_r(v572, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v579.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v571, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v505);
												v588 = v585;
												break 'b65;
											} else {
												v588 = v505;
												break 'b65;
											}
										}
										v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(8 * r))));
										v592 = add_r(v589, sub_r(splat(3u32 as u32), and_r(v588, splat(1))));
										v596 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v17 as u64))) as *const u32, v592.0[r], v444.0[r])));
										v599 = bsl_r(v444, v596, v419);
										if v445 {
											v601 = v418.wrapping_add(1u32);
											(v417, v418, v419) = (v444, v601, v599);
											continue 'l32;
										} else {
											v422 = v599;
											break 'b40;
										}
									} else {
										v422 = v419;
										break 'b40;
									}
								} else {
									v422 = v419;
									break 'b40;
								}
							}
							'b49: {
								v423 = v422;
								v425 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v423.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v426 = and_r(v406, v425);
								v427 = f32::from_bits(2143289344u32 as u32);
								v428 = bsl_r(v426, splat(v427.to_bits()), v400);
								v429 = bsl_r(v426, splat(v427.to_bits()), v401);
								v430 = orr_r(v399, v426);
								v431 = bic_r(v406, v430);
								v432 = any(&v431);
								if v432 {
									v606 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v423, splat((1i64 as i32) as u32)));
									v607 = fla((cx.fp as u64).wrapping_add(19968), 4);
									v609 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v21 as u64))) as *const u32, v398.0[r], v431.0[r])));
									{ let p = ((cx.fp as u64).wrapping_add(19968)) as *mut u32; let v: R<1> = v609; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v431.0[r], v.0[r], o)); } }
									v611 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(8 * r))));
									v612 = mul_r(splat(2u32 as u32), v606);
									v616 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v612.0[r], v431.0[r])));
									v617 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v611.0[r], v616.0[r], v429.0[r])));
									v618 = bsl_r(v431, v617, v429);
									v619 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19968)) as *const u32).add(8 * r))));
									v620 = add_r(v612, splat(1u32 as u32));
									v624 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v22 as u64))) as *const u32, v620.0[r], v431.0[r])));
									v625 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v619.0[r], v624.0[r], v428.0[r])));
									v626 = bsl_r(v431, v625, v428);
									(v629, v630) = (v626, v618);
									break 'b49;
								} else {
									(v629, v630) = (v428, v429);
									break 'b49;
								}
							}
							if v432 {
								v632 = add_r(v398, splat(v66 as u32));
								(v397, v398, v399, v400, v401) = (v431, v632, v430, v629, v630);
								continue 'l21;
							} else {
								(v126, v127) = (v630, v629);
								break 'b14;
							}
						}
					} else {
						(v126, v127) = (v401, v400);
						break 'b14;
					}
				} else {
					(v126, v127) = (v401, v400);
					break 'b14;
				}
			}
		} else {
			(v126, v127) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v636 = mul_r(splat((2i64 as i32) as u32), v102);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(v636), splat64(4u64 as u64))), v13, v126);
			sta_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v636, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v13, v127);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v13);
	(st.add(48) as *mut u32).write_unaligned(v66);
	(st.add(64) as *mut u32).write_unaligned(v105);
	(st.add(80) as *mut R<1>).write_unaligned(v107);
	(st.add(112) as *mut R<1>).write_unaligned(v108);
	(st.add(144) as *mut R<1>).write_unaligned(v116);
	(st.add(176) as *mut R<1>).write_unaligned(v117);
	(st.add(208) as *mut R<1>).write_unaligned(v119);
	(st.add(240) as *mut bool).write_unaligned(v120);
	(st.add(256) as *mut R<1>).write_unaligned(v126);
	(st.add(288) as *mut R<1>).write_unaligned(v127);
	return 1;
}

/// `predictValuesForestKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6f2afacd576f762(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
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
	let mut v132: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v518: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v313: bool;
	let mut v327: bool;
	let mut v315: R<1>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: f32;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v250: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v340: R<2>;
	let mut v345: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v374: R<1>;
	let mut v379: R<1>;
	let mut v383: R<1>;
	let mut v430: R<1>;
	let mut v385: R<1>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v399: R<1>;
	let mut v404: R<1>;
	let mut v409: R<1>;
	let mut v414: R<1>;
	let mut v419: R<1>;
	let mut v424: R<1>;
	let mut v428: R<1>;
	let mut v514: R<1>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v442: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v451: R<2>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v461: R<1>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v483: u32;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v288: R<1>;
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
		v112 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v113 = bsl_r(v19, { let w0 = words1(v111); let w1 = words1(splat(v110 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v115 = add_r(splat(v104.wrapping_mul(v110) as u32), v112);
		v116 = v65.checked_div(v67).unwrap_or(0);
		v117 = bsl_r(v19, { let w0 = words1(v115); let w1 = words1(splat(v116 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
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
				v132 = fla((cx.fp as u64).wrapping_add(19200), 4);
				if ((0u32 < v69)) {
					v141 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(0u64), v22, v23, v24, v25, v119);
					v144 = v141;
					break 'b15;
				} else {
					v144 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b21: {
				{ let p = ((cx.fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = v144; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v128.0[r], v.0[r], o)); } }
				if ((1u32 < v69)) {
					v149 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(32u64), v22, v23, v24, v25, v119);
					v152 = v149;
					break 'b21;
				} else {
					v152 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				if ((2u32 < v69)) {
					v156 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(64u64), v22, v23, v24, v25, v119);
					v159 = v156;
					break 'b24;
				} else {
					v159 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				if ((3u32 < v69)) {
					v163 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(96u64), v22, v23, v24, v25, v119);
					v166 = v163;
					break 'b27;
				} else {
					v166 = splat(0u32 as u32);
					break 'b27;
				}
			}
			'b30: {
				if ((4u32 < v69)) {
					v170 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(128u64), v22, v23, v24, v25, v119);
					v173 = v170;
					break 'b30;
				} else {
					v173 = splat(0u32 as u32);
					break 'b30;
				}
			}
			'b33: {
				if ((5u32 < v69)) {
					v177 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(160u64), v22, v23, v24, v25, v119);
					v180 = v177;
					break 'b33;
				} else {
					v180 = splat(0u32 as u32);
					break 'b33;
				}
			}
			'b36: {
				if ((6u32 < v69)) {
					v184 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(192u64), v22, v23, v24, v25, v119);
					v187 = v184;
					break 'b36;
				} else {
					v187 = splat(0u32 as u32);
					break 'b36;
				}
			}
			'b39: {
				if ((7u32 < v69)) {
					v191 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(224u64), v22, v23, v24, v25, v119);
					v194 = v191;
					break 'b39;
				} else {
					v194 = splat(0u32 as u32);
					break 'b39;
				}
			}
			'b44: {
				v195 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(8 * r))));
				v197 = orr_r(v195, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v152.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v199 = orr_r(v159, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v166.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v201 = orr_r(v173, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v180.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				v203 = orr_r(v187, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
				if ((!v131)) {
					'b45: {
						if ((8u32 < v69)) {
							v225 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(256u64), v22, v23, v24, v25, v119);
							v228 = v225;
							break 'b45;
						} else {
							v228 = splat(0u32 as u32);
							break 'b45;
						}
					}
					'b51: {
						if ((9u32 < v69)) {
							v232 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(288u64), v22, v23, v24, v25, v119);
							v235 = v232;
							break 'b51;
						} else {
							v235 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b57: {
						if ((10u32 < v69)) {
							v239 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(320u64), v22, v23, v24, v25, v119);
							v242 = v239;
							break 'b57;
						} else {
							v242 = splat(0u32 as u32);
							break 'b57;
						}
					}
					'b65: {
						if ((11u32 < v69)) {
							v246 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(352u64), v22, v23, v24, v25, v119);
							v249 = v246;
							break 'b65;
						} else {
							v249 = splat(0u32 as u32);
							break 'b65;
						}
					}
					'b74: {
						v250 = fla((cx.fp as u64).wrapping_add(24320), 4);
						if ((12u32 < v69)) {
							v254 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(384u64), v22, v23, v24, v25, v119);
							v257 = v254;
							break 'b74;
						} else {
							v257 = splat(0u32 as u32);
							break 'b74;
						}
					}
					'b82: {
						{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = v257; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v128.0[r], v.0[r], o)); } }
						if ((13u32 < v69)) {
							v262 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(416u64), v22, v23, v24, v25, v119);
							v265 = v262;
							break 'b82;
						} else {
							v265 = splat(0u32 as u32);
							break 'b82;
						}
					}
					'b88: {
						if ((14u32 < v69)) {
							v269 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(448u64), v22, v23, v24, v25, v119);
							v272 = v269;
							break 'b88;
						} else {
							v272 = splat(0u32 as u32);
							break 'b88;
						}
					}
					'b93: {
						if ((15u32 < v69)) {
							v276 = i683c94803c271daf(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v128, v21.wrapping_add(480u64), v22, v23, v24, v25, v119);
							v279 = v276;
							break 'b93;
						} else {
							v279 = splat(0u32 as u32);
							break 'b93;
						}
					}
					v281 = orr_r(v228, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v235.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v283 = orr_r(v242, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v249.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v284 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(8 * r))));
					v286 = orr_r(v284, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v265.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					v288 = orr_r(v272, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v279.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(v209, v210, v211, v212) = (v281, v283, v286, v288);
					break 'b44;
				} else {
					(v209, v210, v211, v212) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b44;
				}
			}
			v213 = add_r(v117, splat(1u32 as u32));
			v217 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v213.0[r], v128.0[r])));
			v221 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v28 as u64))) as *const u32, v117.0[r], v128.0[r])));
			v222 = add_r(v221, v113);
			(v290, v291, v292, v293, v294) = (v128, v222, v42, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l46: loop {
				v295 = any(&v290);
				if v295 {
					v298 = clt_r(v291, v217);
					v299 = and_r(v290, v298);
					v300 = any(&v299);
					if v300 {
						v304 = mul64(cat_w(v291, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v306 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v29 as u64))) as *const u32, v291.0[r], v299.0[r])));
						v307 = v306;
						(v310, v311, v312) = (v299, 0u32, v307);
						'l56: loop {
							'b64: {
								v313 = any(&v310);
								if v313 {
									'b66: {
										v327 = (v311 < v71);
										if v327 {
											v332 = bsl_r(v310, R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v312.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(if v327 { u32::MAX } else { 0 }));
											v335 = v332;
											break 'b66;
										} else {
											v335 = splat(if v327 { u32::MAX } else { 0 });
											break 'b66;
										}
									}
									v336 = v335;
									v337 = and_r(v310, v336);
									v338 = any(&v337);
									if v338 {
										'b81: {
											v340 = fla((cx.fp as u64).wrapping_add(24320), 4);
											{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v312.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v337.0[r], v.0[r], o)); } }
											v345 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(8 * r))));
											v349 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v345.0[r], v337.0[r])));
											v350 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(8 * r))));
											v351 = add_r(v350, splat(1u32 as u32));
											v355 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v351.0[r], v337.0[r])));
											v356 = and_r(v349, splat(65535u32 as u32));
											v357 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v349.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32)))));
											if v131 {
												v360 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v364 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(0u32 as u32)), splat(1))), v197);
												v369 = orr_r(v364, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(1u32 as u32)), splat(1))), v199));
												v374 = orr_r(v369, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(2u32 as u32)), splat(1))), v201));
												v379 = orr_r(v374, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v360, splat(3u32 as u32)), splat(1))), v203));
												v383 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v379.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v383;
												break 'b81;
											} else {
												v385 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v356.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
												v389 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(0u32 as u32)), splat(1))), v197);
												v394 = orr_r(v389, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(1u32 as u32)), splat(1))), v199));
												v399 = orr_r(v394, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(2u32 as u32)), splat(1))), v201));
												v404 = orr_r(v399, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(3u32 as u32)), splat(1))), v203));
												v409 = orr_r(v404, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(4u32 as u32)), splat(1))), v209));
												v414 = orr_r(v409, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(5u32 as u32)), splat(1))), v210));
												v419 = orr_r(v414, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(6u32 as u32)), splat(1))), v211));
												v424 = orr_r(v419, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v385, splat(7u32 as u32)), splat(1))), v212));
												v428 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v424.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(and_r(v356, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))).0[r], vdupq_n_u32(31))))))), splat(65535u32 as u32));
												v430 = v428;
												break 'b81;
											}
										}
										'b87: {
											v431 = ceq_r(v357, splat(1u32 as u32));
											v432 = clt_r(v430, v355);
											v433 = and_r(v431, splat(1));
											v435 = and_r(v433, and_r(v432, splat(1)));
											v436 = ceq_r(v357, splat(0u32 as u32));
											v437 = ceq_r(v430, v355);
											v438 = and_r(v436, splat(1));
											v442 = cne_r(orr_r(v435, and_r(v438, and_r(v437, splat(1)))), R([vdupq_n_u32(0); 1]));
											v444 = ceq_r(v357, splat(2u32 as u32));
											v445 = and_r(v337, v444);
											v446 = any(&v445);
											if v446 {
												v451 = add64(splat64(v27 as u64), mul64(cat_w(mul_r(v355, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v453 = and_r(v430, splat(0xffff));
												v454 = clt_r(v453, splat(512u32 as u32));
												v455 = v454;
												v456 = and_r(v445, v455);
												v461 = lda_u32(add64(v451, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v453.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v456);
												v467 = bsl_r(v445, and_r(v454, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v461.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v453, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), v442);
												v470 = v467;
												break 'b87;
											} else {
												v470 = v442;
												break 'b87;
											}
										}
										v471 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(8 * r))));
										v474 = add_r(v471, sub_r(splat(3u32 as u32), and_r(v470, splat(1))));
										v478 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v26 as u64))) as *const u32, v474.0[r], v337.0[r])));
										v481 = bsl_r(v337, v478, v312);
										if v338 {
											v483 = v311.wrapping_add(1u32);
											(v310, v311, v312) = (v337, v483, v481);
											continue 'l56;
										} else {
											v315 = v481;
											break 'b64;
										}
									} else {
										v315 = v312;
										break 'b64;
									}
								} else {
									v315 = v312;
									break 'b64;
								}
							}
							'b73: {
								v316 = v315;
								v318 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v316.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v319 = and_r(v299, v318);
								v320 = f32::from_bits(2143289344u32 as u32);
								v321 = bsl_r(v319, splat(v320.to_bits()), v293);
								v322 = bsl_r(v319, splat(v320.to_bits()), v294);
								v323 = orr_r(v292, v319);
								v324 = bic_r(v299, v323);
								v325 = any(&v324);
								if v325 {
									v488 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v316, splat((1i64 as i32) as u32)));
									v489 = fla((cx.fp as u64).wrapping_add(24320), 4);
									v491 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v30 as u64))) as *const u32, v291.0[r], v324.0[r])));
									{ let p = ((cx.fp as u64).wrapping_add(24320)) as *mut u32; let v: R<1> = v491; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v324.0[r], v.0[r], o)); } }
									v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(8 * r))));
									v494 = mul_r(splat(2u32 as u32), v488);
									v498 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v494.0[r], v324.0[r])));
									v499 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v493.0[r], v498.0[r], v322.0[r])));
									v500 = bsl_r(v324, v499, v322);
									v501 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(24320)) as *const u32).add(8 * r))));
									v502 = add_r(v494, splat(1u32 as u32));
									v506 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v502.0[r], v324.0[r])));
									v507 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v501.0[r], v506.0[r], v321.0[r])));
									v508 = bsl_r(v324, v507, v321);
									(v511, v512) = (v508, v500);
									break 'b73;
								} else {
									(v511, v512) = (v321, v322);
									break 'b73;
								}
							}
							if v325 {
								v514 = add_r(v291, splat(v73 as u32));
								(v290, v291, v292, v293, v294) = (v324, v514, v323, v511, v512);
								continue 'l46;
							} else {
								(v136, v137) = (v512, v511);
								break 'b14;
							}
						}
					} else {
						(v136, v137) = (v294, v293);
						break 'b14;
					}
				} else {
					(v136, v137) = (v294, v293);
					break 'b14;
				}
			}
		} else {
			(v136, v137) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b20: {
		if ((v73 != 1u32)) {
			v518 = mul_r(splat((2i64 as i32) as u32), v107);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(v518), splat64(4u64 as u64))), v19, v136);
			sta_u32(add64(splat64(v33 as u64), mul64(sx64(add_r(v518, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v19, v137);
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
	(st.add(256) as *mut R<1>).write_unaligned(v136);
	(st.add(288) as *mut R<1>).write_unaligned(v137);
	return 1;
}

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idedfb054ff81e4cc(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v0: R<1>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v62: R<1>;
	let mut v149: u16;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v160: u64;
	let mut v167: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(48) as *const u32).read_unaligned();
	v75 = (st.add(64) as *const u32).read_unaligned();
	v110 = (st.add(80) as *const u32).read_unaligned();
	v116 = (st.add(96) as *const u32).read_unaligned();
	v117 = (st.add(112) as *const u64).read_unaligned();
	v129 = (st.add(128) as *const u64).read_unaligned();
	v132 = (st.add(144) as *const u64).read_unaligned();
	v136 = (st.add(160) as *const u64).read_unaligned();
	v138 = (st.add(176) as *const u64).read_unaligned();
	v140 = (st.add(192) as *const R<1>).read_unaligned();
	v142 = (st.add(224) as *const R<1>).read_unaligned();
	v145 = (st.add(256) as *const u32).read_unaligned();
	'b3: {
		v149 = (((v138.wrapping_add((((v145 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
		v150 = (v149 as u32);
		v152 = ceq_r(v62, splat(0u32 as u32));
		v153 = and_r(v0, v152);
		v154 = any(&v153);
		if v154 {
			v160 = v132.wrapping_add((((v149 as u64)).wrapping_mul(12u64)));
			core::ptr::copy((v117 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v167 = v136.wrapping_add((((v150.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
		v168 = clt_r(v62, splat(v116 as u32));
		v169 = v168;
		v170 = and_r(v0, v169);
		v173 = add64(splat64(v167 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v174 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v167 as u64))) as *const u32, v140.0[r], v170.0[r])));
		v177 = and_r(v168, cne_r(and_r(v174, v142), splat(0u32 as u32)));
		v178 = v177;
		v179 = and_r(v0, v178);
		v180 = any(&v179);
		if v180 {
			v183 = add_r(splat(v150.wrapping_mul(v116) as u32), v62);
			cpy(at(0u64.wrapping_add((v129 as u64)), v183, 12), [(v117 as u64); 8], &v179, 12);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v0);
	(st.add(48) as *mut u32).write_unaligned(v31);
	(st.add(64) as *mut u32).write_unaligned(v75);
	(st.add(80) as *mut u32).write_unaligned(v110);
	(st.add(96) as *mut u32).write_unaligned(v116);
	(st.add(112) as *mut u64).write_unaligned(v117);
	(st.add(128) as *mut u64).write_unaligned(v129);
	(st.add(144) as *mut u64).write_unaligned(v132);
	(st.add(160) as *mut u64).write_unaligned(v136);
	(st.add(176) as *mut u64).write_unaligned(v138);
	(st.add(192) as *mut R<1>).write_unaligned(v140);
	(st.add(224) as *mut R<1>).write_unaligned(v142);
	(st.add(256) as *mut u32).write_unaligned(v145);
	(st.add(272) as *mut R<2>).write_unaligned(v173);
	(st.add(336) as *mut R<1>).write_unaligned(v177);
	return 2;
}

/// `markCodesKernel`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0ecb16a97b1fc55(cx: Cx) {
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
	let mut v47: bool;
	let mut v33: u32;
	let mut v38: u32;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
		v52 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(8 * r), v46.0[r])));
		v54 = clt_r(v52, splat(v12 as u32));
		v55 = bic_r(v46, v54);
		v56 = bsl_r(v55, splat(v12 as u32), v52);
		{ let i = words1(v56); stj_u32(v46, splat(1u32 as u32), |j| ((0u64.wrapping_add((v4 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return;
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s region 1 (Split(153, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie156a8ee38bc3dd2(cx: Cx, st: *mut u8) -> u32 {
	let mut v79: u64;
	let mut v58: R<1>;
	let mut v57: u32;
	let mut v7: u64;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: u64;
	let mut v161: u64;
	v58 = iota(cx.lid0);
	v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
	v79 = (st.add(64) as *const u64).read_unaligned();
	v155 = ceq_r(v58, splat(0u32 as u32));
	v156 = any(&v155);
	if v156 {
		v160 = v7.wrapping_add((((v57 as u64)).wrapping_mul(12u64)));
		v161 = v79.wrapping_add(0u64);
		core::ptr::copy((v161 as u64) as *const u8, (v160 as u64) as *mut u8, 12);
		return 4294967295;
	} else {
		return 4294967295;
	}
}

/// `scanFlatTreesKernel`'s chunk of some lanes.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1a91b30fd50643a(cx: Cx, k: R<1>) {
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
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v35: u32;
	let mut v40: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v81: u32;
	'b5: {
		v0 = k;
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
	v48 = and_r(v0, v47);
	v49 = bic_r(v0, v48);
	v50 = any(&v49);
	if v50 {
		if v50 {
			if ((0u32 < v14)) {
				(v54, v55, v56, v57) = (0u32, 0u32, 0u32, 0u32);
				'l16: loop {
					v60 = v2.wrapping_add((((v54 as u64)).wrapping_mul(32u64)));
					(((v60 as u64)) as *mut u32).write_unaligned(v55);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v56);
					(((v60.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v57);
					v67 = (((v60.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v68 = v55.wrapping_add(v67);
					v70 = (((v60.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v71 = v56.wrapping_add(v70);
					v73 = (((v60.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v74 = v57.wrapping_add(v73);
					if v50 {
						v81 = v54.wrapping_add(1u32);
						if v50 {
							if ((v81 < v14)) {
								(v54, v55, v56, v57) = (v81, v68, v71, v74);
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

