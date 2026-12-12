//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `decompressRowsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8047842e0c4ae89(cx: Cx) {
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
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v174: R<1>;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v194: R<2>;
	let mut v192: R<2>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v198: R<2>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v221: R<2>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v249: R<1>;
	let mut v255: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v242: R<1>;
	let mut v244: f32;
	let mut v256: R<1>;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v266: R<2>;
	let mut v270: R<1>;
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
				'b31: {
					v140 = (v93 as i64);
					v142 = mul64(splat64(v140 as u64), cat_w(v125, R([vdupq_n_u32(0); 1])));
					v144 = lo::<1, 2>(sar64(v142, ((6i64 as i64) as u32) % 64));
					v148 = lo::<1, 2>(sub64(v142, cat_w(R([{ let r = 0usize; vshlq_u32(v144.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1]))));
					v150 = cge_r(v144, splat(v34 as u32));
					v151 = and_r(v136, v150);
					v152 = bic_r(v136, v151);
					v153 = any(&v152);
					if v153 {
						'b32: {
							v157 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v148));
							v158 = sub_r(splat(v93 as u32), v157);
							v162 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v152, v144), 8);
							v164 = shrv64(v162, and_r(lo::<1, 2>(cat_w(v148, R([vdupq_n_u32(0); 1]))), splat(63)));
							v166 = cgt_r(v158, splat(0u32 as u32));
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								v174 = add_r(v144, splat(1u32 as u32));
								v178 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v167, v174), 8);
								v182 = bsl_w(v167, orr_r(v164, shlv64(v178, and_r(lo::<1, 2>(cat_w(v157, R([vdupq_n_u32(0); 1]))), splat(63)))), v164);
								v185 = v182;
								break 'b32;
							} else {
								v185 = v164;
								break 'b32;
							}
						}
						v187 = bsl_w(v152, and_r(v185, splat64(v102 as u64)), splat64(0u64 as u64));
						v171 = v187;
						break 'b31;
					} else {
						v171 = splat64(0u64 as u64);
						break 'b31;
					}
				}
				'b35: {
					if ((v103 == 0u32)) {
						v189 = cat_w(v125, R([vdupq_n_u32(0); 1]));
						v194 = v189;
						break 'b35;
					} else {
						v192 = and_r(v171, splat64(((v111 as u64)) as u64));
						v194 = v192;
						break 'b35;
					}
				}
				'b38: {
					v196 = bsl_r(v136, (lo::<1, 2>(v194)), v126);
					v197 = (v38 as u64);
					v198 = shr64(v171, (v197 as u32) % 64);
					v201 = lo::<1, 2>(and_r(v198, splat64(((v120 as u64)) as u64)));
					if ((v42 == (0i64 as i32))) {
						v205 = R([{ let r = 0usize; vfmulq_f32_bits(R([{ let r = 0usize; vcvtq_f32_u32_bits(v201.0[r]) }]).0[r], splat(v44.to_bits()).0[r]) }]);
						v209 = v205;
						break 'b38;
					} else {
						if ((v42 == (2i64 as i32))) {
							v235 = v201;
							v209 = v235;
							break 'b38;
						} else {
							if ((v42 == (1i64 as i32))) {
								v242 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v10 as u64))) as *const u32, v201.0[r], v136.0[r]) }]);
								v209 = v242;
								break 'b38;
							} else {
								v244 = f32::from_bits(2139095040u32 as u32);
								v209 = splat(v244.to_bits());
								break 'b38;
							}
						}
					}
				}
				'b45: {
					v210 = bsl_r(v136, v209, v127);
					v213 = bsl_r(v136, ne64(and_r(v171, splat64(v122 as u64)), splat64(0u64 as u64)), v128);
					v214 = fla((fp as u64).wrapping_add(16896), 4);
					{ let v = v196; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					{ let v = v210; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v136, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					{ let v = and_r(v213, splat(1)); stj_u8(v136, v, |j| (((fp as u64).wrapping_add(16896).wrapping_add(256u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
					v221 = fla((fp as u64).wrapping_add(11008), 4);
					cpyw((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(16896), &v136, 12);
					v224 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v226 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v228 = cne_r(ld_u8((((fp as u64).wrapping_add(11008).wrapping_add(256u64)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v229 = bsl_r(v136, v224, v129);
					v230 = bsl_r(v136, v226, v130);
					v231 = bsl_r(v136, v228, v131);
					if ((v46 != 0u32)) {
						v249 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v229.0[r], v136.0[r]) }]);
						v255 = v249;
						break 'b45;
					} else {
						v251 = v231;
						v252 = bic_r(v136, v251);
						v253 = bsl_r(v252, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v255 = v253;
						break 'b45;
					}
				}
				v256 = mul_r(splat(2u32 as u32), v125);
				v259 = add64(splat64(v12 as u64), mul64(cat_w(v256, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v261 = R([{ let r = 0usize; vfmaq_f32_bits(eor_r(v230, splat(0x8000_0000u32)).0[r], v255.0[r], v230.0[r]) }]);
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v261, v256, v136); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v263 = add_r(v256, splat(1u32 as u32));
				v266 = add64(splat64(v12 as u64), mul64(cat_w(v263, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (R([{ let r = 0usize; vfmulq_f32_bits(v230.0[r], v255.0[r]) }]), v263, v136); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				if v137 {
					v270 = add_r(v125, splat(v88 as u32));
					(v124, v125, v126, v127, v128, v129, v130, v131) = (v136, v270, v196, v210, v213, v229, v230, v231);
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

/// `countFlatTreesBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8752fcf191029d0(cx: Cx) {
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
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: bool;
	let mut v126: u64;
	let mut v138: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v145: u32;
	let mut v149: bool;
	let mut v153: u64;
	let mut v154: i16;
	let mut v159: u64;
	let mut v160: i16;
	let mut v193: u64;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v165: u64;
	let mut v166: i32;
	let mut v167: u64;
	let mut v168: i32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v211: u32;
	let mut v213: u8;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u8;
	let mut v217: u32;
	let mut v173: u64;
	let mut v174: i32;
	let mut v175: u64;
	let mut v176: i32;
	let mut v226: u64;
	let mut v230: i16;
	let mut v234: u32;
	let mut v181: u64;
	let mut v182: i32;
	let mut v183: u64;
	let mut v184: i32;
	let mut v220: bool;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v224: u32;
	let mut v248: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v357: u64;
	let mut v358: i16;
	let mut v373: bool;
	let mut v374: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v365: u64;
	let mut v366: i16;
	let mut v367: u32;
	let mut v369: u32;
	let mut v263: i16;
	let mut v278: bool;
	let mut v279: u32;
	let mut v376: u32;
	let mut v377: i16;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v428: u64;
	let mut v432: u64;
	let mut v437: u32;
	let mut v439: u32;
	let mut v270: u64;
	let mut v271: i16;
	let mut v272: u32;
	let mut v274: u32;
	let mut v391: u64;
	let mut v392: i16;
	let mut v281: u32;
	let mut v282: i16;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u64;
	let mut v290: u64;
	let mut v291: u32;
	let mut v333: u64;
	let mut v337: u64;
	let mut v342: u32;
	let mut v344: u32;
	let mut v397: u64;
	let mut v398: i16;
	let mut v296: u64;
	let mut v297: i16;
	let mut v403: u64;
	let mut v404: i32;
	let mut v405: u64;
	let mut v406: i32;
	let mut v302: u64;
	let mut v303: i16;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	let mut v308: u64;
	let mut v309: i32;
	let mut v310: u64;
	let mut v311: i32;
	let mut v419: u64;
	let mut v420: i32;
	let mut v421: u64;
	let mut v422: i32;
	let mut v316: u64;
	let mut v317: i32;
	let mut v318: u64;
	let mut v319: i32;
	let mut v324: u64;
	let mut v325: i32;
	let mut v326: u64;
	let mut v327: i32;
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
						v131 = (((v120.wrapping_add(0u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = (v131 > 0u32);
						v135 = v132;
						break 'b25;
					} else {
						v135 = v122;
						break 'b25;
					}
				}
				'b30: {
					if v135 {
						v138 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v141 = v11.wrapping_add((((v138 as u64)).wrapping_mul(40u64)));
						v142 = (fp as u64).wrapping_add(18432);
						core::ptr::copy((v141 as u64) as *const u8, (v142 as u64) as *mut u8, 40);
						v144 = (fp as u64).wrapping_add(18464);
						v145 = (((v144 as u64)) as *const u32).read_unaligned();
						if ((v145 == 0u32)) {
							v149 = false;
							break 'b30;
						} else {
							v153 = (fp as u64).wrapping_add(18436);
							v154 = (((v153 as u64)) as *const i16).read_unaligned();
							if ((((v154 as i32)) < (0i64 as i32))) {
								v149 = false;
								break 'b30;
							} else {
								v159 = (fp as u64).wrapping_add(18438);
								v160 = (((v159 as u64)) as *const i16).read_unaligned();
								if ((((v160 as i32)) < (0i64 as i32))) {
									v149 = false;
									break 'b30;
								} else {
									v165 = (fp as u64).wrapping_add(18448);
									v166 = (((v165 as u64)) as *const i32).read_unaligned();
									v167 = (fp as u64).wrapping_add(18460);
									v168 = (((v167 as u64)) as *const i32).read_unaligned();
									if ((v166.wrapping_add(v168) == (0i64 as i32))) {
										v149 = false;
										break 'b30;
									} else {
										v173 = (fp as u64).wrapping_add(18440);
										v174 = (((v173 as u64)) as *const i32).read_unaligned();
										v175 = (fp as u64).wrapping_add(18452);
										v176 = (((v175 as u64)) as *const i32).read_unaligned();
										if ((v174.wrapping_add(v176) == (0i64 as i32))) {
											v149 = false;
											break 'b30;
										} else {
											v181 = (fp as u64).wrapping_add(18444);
											v182 = (((v181 as u64)) as *const i32).read_unaligned();
											v183 = (fp as u64).wrapping_add(18456);
											v184 = (((v183 as u64)) as *const i32).read_unaligned();
											if ((v182.wrapping_add(v184) == (0i64 as i32))) {
												v149 = false;
												break 'b30;
											} else {
												v149 = true;
												break 'b30;
											}
										}
									}
								}
							}
						}
					} else {
						v149 = v135;
						break 'b30;
					}
				}
				if ((!v149)) {
					(((v85 as u64)) as *mut u32).write_unaligned(1u32);
					(((v93 as u64)) as *mut u32).write_unaligned(2147483648u32);
					break 'b24;
				} else {
					v193 = v20.wrapping_add(0u64);
					v195 = (((v120.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					(((v193 as u64)) as *mut u32).write_unaligned(v195);
					(((v21.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(((v22.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
					(v202, v203, v204, v205, v206) = (1u32, 0u32, 0u32, 0u32, 0u32);
					'l37: loop {
						'b50: {
							'b55: {
								v207 = v202.wrapping_sub(1u32);
								v208 = (v207 as u64);
								v211 = (((v20.wrapping_add(v208.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
								v213 = (((v21.wrapping_add(v208) as u64)) as *const u8).read_unaligned();
								v214 = (v213 as u32);
								v215 = v22.wrapping_add(v208);
								v216 = (((v215 as u64)) as *const u8).read_unaligned();
								v217 = (v216 as u32);
								if ((v217 == 0u32)) {
									v226 = (v211 as u64);
									v230 = (((v11.wrapping_add(v226.wrapping_mul(40u64)).wrapping_add(4u64) as u64)) as *const i16).read_unaligned();
									v234 = (((v8.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v234 & 65535u32)) == 65535u32)) {
										(v220, v221, v222, v223, v224) = (false, v203, v205, v204, v206);
										break 'b50;
									} else {
										'b58: {
											v248 = v203.wrapping_add(1u32);
											if ((((v234.wrapping_shr(24u32 as u32) & 255u32)) == 2u32)) {
												v253 = v204.wrapping_add(1u32);
												v256 = v253;
												break 'b58;
											} else {
												v256 = v204;
												break 'b58;
											}
										}
										'b72: {
											(((v215 as u64)) as *mut u8).write_unaligned(1u8);
											v259 = v12.wrapping_add(v226.wrapping_mul(4u64));
											v260 = v214.wrapping_add(1u32);
											if ((v260 < v121)) {
												v263 = (((v259 as u64)) as *const i16).read_unaligned();
												if ((((v263 as i32)) >= (0i64 as i32))) {
													v270 = v120.wrapping_add((((v260 as u64)).wrapping_mul(8u64)));
													v271 = (((v259 as u64)) as *const i16).read_unaligned();
													v272 = (v271 as u32);
													v274 = (((v270.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v272 < v274)) {
														v281 = (((v270 as u64)) as *const u32).read_unaligned();
														v282 = (((v259 as u64)) as *const i16).read_unaligned();
														v284 = v281.wrapping_add(((v282 as u32)));
														v287 = v11.wrapping_add((((v284 as u64)).wrapping_mul(40u64)));
														v288 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v287 as u64) as *const u8, (v288 as u64) as *mut u8, 40);
														v290 = (fp as u64).wrapping_add(18464);
														v291 = (((v290 as u64)) as *const u32).read_unaligned();
														if ((v291 == 0u32)) {
															(v278, v279) = (false, v284);
															break 'b72;
														} else {
															v296 = (fp as u64).wrapping_add(18436);
															v297 = (((v296 as u64)) as *const i16).read_unaligned();
															if ((((v297 as i32)) < (0i64 as i32))) {
																(v278, v279) = (false, v284);
																break 'b72;
															} else {
																v302 = (fp as u64).wrapping_add(18438);
																v303 = (((v302 as u64)) as *const i16).read_unaligned();
																if ((((v303 as i32)) < (0i64 as i32))) {
																	(v278, v279) = (false, v284);
																	break 'b72;
																} else {
																	v308 = (fp as u64).wrapping_add(18448);
																	v309 = (((v308 as u64)) as *const i32).read_unaligned();
																	v310 = (fp as u64).wrapping_add(18460);
																	v311 = (((v310 as u64)) as *const i32).read_unaligned();
																	if ((v309.wrapping_add(v311) == (0i64 as i32))) {
																		(v278, v279) = (false, v284);
																		break 'b72;
																	} else {
																		v316 = (fp as u64).wrapping_add(18440);
																		v317 = (((v316 as u64)) as *const i32).read_unaligned();
																		v318 = (fp as u64).wrapping_add(18452);
																		v319 = (((v318 as u64)) as *const i32).read_unaligned();
																		if ((v317.wrapping_add(v319) == (0i64 as i32))) {
																			(v278, v279) = (false, v284);
																			break 'b72;
																		} else {
																			v324 = (fp as u64).wrapping_add(18444);
																			v325 = (((v324 as u64)) as *const i32).read_unaligned();
																			v326 = (fp as u64).wrapping_add(18456);
																			v327 = (((v326 as u64)) as *const i32).read_unaligned();
																			if ((v325.wrapping_add(v327) == (0i64 as i32))) {
																				(v278, v279) = (false, v284);
																				break 'b72;
																			} else {
																				(v278, v279) = (true, v284);
																				break 'b72;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v278, v279) = (false, 0u32);
														break 'b72;
													}
												} else {
													(v278, v279) = (false, 0u32);
													break 'b72;
												}
											} else {
												(v278, v279) = (false, 0u32);
												break 'b72;
											}
										}
										if v278 {
											v333 = (v202 as u64);
											(((v20.wrapping_add(v333.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v279);
											v337 = v21.wrapping_add(v333);
											(((v337 as u64)) as *mut u8).write_unaligned(((v260 as u8)));
											(((v22.wrapping_add(v333) as u64)) as *mut u8).write_unaligned(0u8);
											v342 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v342, v248, v256, v205, v206);
											break 'b55;
										} else {
											v344 = v205.wrapping_add(1u32);
											if ((v260 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v260);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v248, v256, v344, v206);
												break 'b55;
											}
										}
									}
								} else {
									if ((v217 == 1u32)) {
										'b61: {
											(((v215 as u64)) as *mut u8).write_unaligned(2u8);
											v352 = v12.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
											v353 = v214.wrapping_add(1u32);
											if ((v353 < v121)) {
												v357 = v352.wrapping_add(2u64);
												v358 = (((v357 as u64)) as *const i16).read_unaligned();
												if ((((v358 as i32)) >= (0i64 as i32))) {
													v365 = v120.wrapping_add((((v353 as u64)).wrapping_mul(8u64)));
													v366 = (((v357 as u64)) as *const i16).read_unaligned();
													v367 = (v366 as u32);
													v369 = (((v365.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
													if ((v367 < v369)) {
														v376 = (((v365 as u64)) as *const u32).read_unaligned();
														v377 = (((v357 as u64)) as *const i16).read_unaligned();
														v379 = v376.wrapping_add(((v377 as u32)));
														v382 = v11.wrapping_add((((v379 as u64)).wrapping_mul(40u64)));
														v383 = (fp as u64).wrapping_add(18432);
														core::ptr::copy((v382 as u64) as *const u8, (v383 as u64) as *mut u8, 40);
														v385 = (fp as u64).wrapping_add(18464);
														v386 = (((v385 as u64)) as *const u32).read_unaligned();
														if ((v386 == 0u32)) {
															(v373, v374) = (false, v379);
															break 'b61;
														} else {
															v391 = (fp as u64).wrapping_add(18436);
															v392 = (((v391 as u64)) as *const i16).read_unaligned();
															if ((((v392 as i32)) < (0i64 as i32))) {
																(v373, v374) = (false, v379);
																break 'b61;
															} else {
																v397 = (fp as u64).wrapping_add(18438);
																v398 = (((v397 as u64)) as *const i16).read_unaligned();
																if ((((v398 as i32)) < (0i64 as i32))) {
																	(v373, v374) = (false, v379);
																	break 'b61;
																} else {
																	v403 = (fp as u64).wrapping_add(18448);
																	v404 = (((v403 as u64)) as *const i32).read_unaligned();
																	v405 = (fp as u64).wrapping_add(18460);
																	v406 = (((v405 as u64)) as *const i32).read_unaligned();
																	if ((v404.wrapping_add(v406) == (0i64 as i32))) {
																		(v373, v374) = (false, v379);
																		break 'b61;
																	} else {
																		v411 = (fp as u64).wrapping_add(18440);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (fp as u64).wrapping_add(18452);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v373, v374) = (false, v379);
																			break 'b61;
																		} else {
																			v419 = (fp as u64).wrapping_add(18444);
																			v420 = (((v419 as u64)) as *const i32).read_unaligned();
																			v421 = (fp as u64).wrapping_add(18456);
																			v422 = (((v421 as u64)) as *const i32).read_unaligned();
																			if ((v420.wrapping_add(v422) == (0i64 as i32))) {
																				(v373, v374) = (false, v379);
																				break 'b61;
																			} else {
																				(v373, v374) = (true, v379);
																				break 'b61;
																			}
																		}
																	}
																}
															}
														}
													} else {
														(v373, v374) = (false, 0u32);
														break 'b61;
													}
												} else {
													(v373, v374) = (false, 0u32);
													break 'b61;
												}
											} else {
												(v373, v374) = (false, 0u32);
												break 'b61;
											}
										}
										if v373 {
											v428 = (v202 as u64);
											(((v20.wrapping_add(v428.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v374);
											v432 = v21.wrapping_add(v428);
											(((v432 as u64)) as *mut u8).write_unaligned(((v353 as u8)));
											(((v22.wrapping_add(v428) as u64)) as *mut u8).write_unaligned(0u8);
											v437 = v202.wrapping_add(1u32);
											(v240, v241, v242, v243, v244) = (v437, v203, v204, v205, v206);
											break 'b55;
										} else {
											v439 = v205.wrapping_add(1u32);
											if ((v353 > v206)) {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v353);
												break 'b55;
											} else {
												(v240, v241, v242, v243, v244) = (v202, v203, v204, v439, v206);
												break 'b55;
											}
										}
									} else {
										(v240, v241, v242, v243, v244) = (v207, v203, v204, v205, v206);
										break 'b55;
									}
								}
							}
							if ((v240 > 0u32)) {
								(v202, v203, v204, v205, v206) = (v240, v241, v242, v243, v244);
								continue 'l37;
							} else {
								(v220, v221, v222, v223, v224) = (true, v241, v243, v242, v244);
								break 'b50;
							}
						}
						if v220 {
							(((v81 as u64)) as *mut u32).write_unaligned(v221);
							(((v85 as u64)) as *mut u32).write_unaligned(v222);
							(((v89 as u64)) as *mut u32).write_unaligned(v223);
							(((v93 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v224)));
							break 'b24;
						} else {
							break 'b24;
						}
					}
				}
			} else {
				break 'b24;
			}
		}
		v126 = v13.wrapping_add(v75.wrapping_mul(32u64));
		core::ptr::copy((v78 as u64) as *const u8, (v126 as u64) as *mut u8, 32);
		return;
	}
}

/// `numericBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc8e290e62d6fe9e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v2: R<1>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v70: R<1>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v79: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v81: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: u32;
	'b5: {
		v2 = R([vdupq_n_u32(u32::MAX); 1]);
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = bic_r(v2, v51);
	v53 = any(&v52);
	if v53 {
		'b15: {
			v55 = cat_w(v49, R([vdupq_n_u32(0); 1]));
			v58 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v52, v49), 8);
			v60 = add64(splat64(v6 as u64), mul64(v55, splat64(4u64 as u64)));
			v63 = eq64(v58, splat64(((9223372036854775808u64 as i64)) as u64));
			v64 = bic_r(v52, v63);
			v65 = any(&v64);
			if v65 {
				(v73, v74, v75, v76) = (v64, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v77 = any(&v73);
						if v77 {
							'b21: {
								v83 = (v74 < 32u32);
								if v83 {
									v87 = bsl_r(v73, clt_r(v75, v76), splat(if v83 { u32::MAX } else { 0 }));
									v90 = v87;
									break 'b21;
								} else {
									v90 = splat(if v83 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v91 = v90;
							v92 = and_r(v73, v91);
							v93 = any(&v92);
							if v93 {
								v96 = R([{ let r = 0usize; vshlq_u32(add_r(v75, v76).0[r], vdupq_n_s32(-1)) }]);
								v100 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v92, v96), 8);
								v102 = lt64s(v100, v58);
								v103 = and_r(v92, v102);
								v104 = bic_r(v92, v102);
								v106 = bsl_r(v103, add_r(v96, splat(1u32 as u32)), v75);
								v107 = bsl_r(v104, v96, v76);
								if v93 {
									v110 = v74.wrapping_add(1u32);
									(v73, v74, v75, v76) = (v92, v110, v106, v107);
									continue 'l14;
								} else {
									v79 = v106;
									break 'b20;
								}
							} else {
								v79 = v75;
								break 'b20;
							}
						} else {
							v79 = v75;
							break 'b20;
						}
					}
					v81 = bsl_r(v64, add_r(splat(v18 as u32), v79), splat(0u32 as u32));
					v70 = v81;
					break 'b15;
				}
			} else {
				v70 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<1> = v70; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v52.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `predictValuesForest1LaneKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide57e27bbff661b4(cx: Cx, k: R<1>) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v22: R<1>;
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
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v43: R<1>;
	let mut v66: bool;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v95: u32;
	let mut v100: u32;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v348: bool;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1365: R<1>;
	let mut v1366: R<1>;
	let mut v1367: R<1>;
	let mut v1368: R<1>;
	let mut v1360: R<1>;
	let mut v1361: R<1>;
	let mut v364: R<2>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: R<2>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v1369: bool;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v394: bool;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: bool;
	let mut v1372: R<1>;
	let mut v1373: R<1>;
	let mut v1374: bool;
	let mut v1604: R<1>;
	let mut v1609: R<1>;
	let mut v407: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<1>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1378: R<2>;
	let mut v1380: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v404: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v1200: bool;
	let mut v1396: R<1>;
	let mut v1397: R<1>;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v710: bool;
	let mut v1203: R<1>;
	let mut v1204: R<1>;
	let mut v1205: bool;
	let mut v1383: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: i32;
	let mut v1398: R<1>;
	let mut v1399: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v426: R<1>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v431: u64;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v715: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v1209: R<2>;
	let mut v1211: R<1>;
	let mut v1214: R<1>;
	let mut v1215: i32;
	let mut v1216: R<1>;
	let mut v1217: R<1>;
	let mut v1389: R<1>;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
	let mut v1394: bool;
	let mut v1559: R<1>;
	let mut v1560: R<1>;
	let mut v1561: f32;
	let mut v1562: R<1>;
	let mut v1563: R<1>;
	let mut v1564: R<1>;
	let mut v1565: R<1>;
	let mut v1566: R<1>;
	let mut v1567: bool;
	let mut v1570: R<1>;
	let mut v1571: R<1>;
	let mut v1572: R<1>;
	let mut v467: R<2>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v477: R<1>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v724: R<1>;
	let mut v726: R<2>;
	let mut v728: R<2>;
	let mut v729: u64;
	let mut v731: R<2>;
	let mut v732: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v758: R<1>;
	let mut v759: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v1218: bool;
	let mut v1409: R<1>;
	let mut v1411: R<2>;
	let mut v1413: R<2>;
	let mut v1414: u64;
	let mut v1416: R<2>;
	let mut v1417: R<1>;
	let mut v1419: R<1>;
	let mut v1420: R<1>;
	let mut v1421: R<1>;
	let mut v1424: R<1>;
	let mut v1425: R<1>;
	let mut v1580: R<1>;
	let mut v1582: R<1>;
	let mut v1583: R<1>;
	let mut v1587: R<2>;
	let mut v1590: R<1>;
	let mut v1591: R<1>;
	let mut v1592: R<1>;
	let mut v1596: R<1>;
	let mut v1597: R<1>;
	let mut v1598: R<1>;
	let mut v1573: R<1>;
	let mut v1574: R<1>;
	let mut v1575: bool;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v765: R<2>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v775: R<1>;
	let mut v781: R<1>;
	let mut v784: R<1>;
	let mut v803: bool;
	let mut v1234: u32;
	let mut v1235: bool;
	let mut v1220: R<1>;
	let mut v1221: R<1>;
	let mut v1427: R<1>;
	let mut v1431: R<1>;
	let mut v1436: R<1>;
	let mut v1441: R<1>;
	let mut v1446: R<1>;
	let mut v1450: R<1>;
	let mut v1497: R<1>;
	let mut v1452: R<1>;
	let mut v1456: R<1>;
	let mut v1461: R<1>;
	let mut v1466: R<1>;
	let mut v1471: R<1>;
	let mut v1476: R<1>;
	let mut v1481: R<1>;
	let mut v1486: R<1>;
	let mut v1491: R<1>;
	let mut v1495: R<1>;
	let mut v1601: R<1>;
	let mut v535: R<2>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v545: R<1>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v808: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v1239: R<1>;
	let mut v1242: R<1>;
	let mut v1222: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: f32;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: bool;
	let mut v1499: R<1>;
	let mut v1500: R<1>;
	let mut v1501: R<1>;
	let mut v1503: R<1>;
	let mut v1504: bool;
	let mut v1549: i32;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v583: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v796: R<1>;
	let mut v817: R<1>;
	let mut v819: R<2>;
	let mut v821: R<2>;
	let mut v822: u64;
	let mut v824: R<2>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v837: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v846: R<1>;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: bool;
	let mut v1327: R<1>;
	let mut v1329: R<1>;
	let mut v1330: R<1>;
	let mut v1334: R<2>;
	let mut v1337: R<1>;
	let mut v1338: R<1>;
	let mut v1339: R<1>;
	let mut v1343: R<1>;
	let mut v1344: R<1>;
	let mut v1345: R<1>;
	let mut v1348: R<1>;
	let mut v1349: R<1>;
	let mut v1507: R<1>;
	let mut v1508: R<1>;
	let mut v1509: R<1>;
	let mut v1511: R<1>;
	let mut v1512: bool;
	let mut v1515: R<1>;
	let mut v603: R<2>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v613: R<1>;
	let mut v619: R<1>;
	let mut v622: R<1>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v868: R<1>;
	let mut v874: R<1>;
	let mut v877: R<1>;
	let mut v896: bool;
	let mut v1248: R<1>;
	let mut v1250: R<2>;
	let mut v1252: R<2>;
	let mut v1253: u64;
	let mut v1255: R<2>;
	let mut v1256: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v1264: R<1>;
	let mut v1268: R<1>;
	let mut v1270: R<1>;
	let mut v1271: R<1>;
	let mut v1272: R<1>;
	let mut v1274: R<1>;
	let mut v1275: R<1>;
	let mut v1277: R<1>;
	let mut v1282: R<1>;
	let mut v1283: bool;
	let mut v1350: R<1>;
	let mut v1351: R<1>;
	let mut v1352: bool;
	let mut v1528: R<2>;
	let mut v1530: R<1>;
	let mut v1531: R<1>;
	let mut v1532: R<1>;
	let mut v1533: R<1>;
	let mut v1538: R<1>;
	let mut v1544: R<1>;
	let mut v1516: R<1>;
	let mut v1517: R<1>;
	let mut v1518: R<1>;
	let mut v1523: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v634: R<2>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v651: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v665: R<1>;
	let mut v666: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v1289: R<2>;
	let mut v1291: R<1>;
	let mut v1292: R<1>;
	let mut v1293: R<1>;
	let mut v1294: R<1>;
	let mut v1299: R<1>;
	let mut v1305: R<1>;
	let mut v1308: R<1>;
	let mut v1355: R<1>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v327: R<1>;
	let mut v671: R<2>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v681: R<1>;
	let mut v687: R<1>;
	let mut v690: R<1>;
	let mut v889: R<1>;
	let mut v910: R<1>;
	let mut v912: R<2>;
	let mut v914: R<2>;
	let mut v915: u64;
	let mut v917: R<2>;
	let mut v918: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v939: R<1>;
	let mut v944: R<1>;
	let mut v945: bool;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v1309: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1316: R<1>;
	let mut v1317: R<1>;
	let mut v1318: bool;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v951: R<2>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v961: R<1>;
	let mut v967: R<1>;
	let mut v970: R<1>;
	let mut v989: bool;
	let mut v1321: i32;
	let mut v703: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v1011: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v982: R<1>;
	let mut v1020: R<1>;
	let mut v1022: R<2>;
	let mut v1024: R<2>;
	let mut v1025: u64;
	let mut v1027: R<2>;
	let mut v1028: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1034: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1040: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1049: R<1>;
	let mut v1054: R<1>;
	let mut v1055: bool;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: f32;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v1061: R<2>;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1071: R<1>;
	let mut v1077: R<1>;
	let mut v1080: R<1>;
	let mut v1096: R<1>;
	let mut v1098: R<1>;
	let mut v1100: R<1>;
	let mut v1102: R<1>;
	let mut v1105: R<1>;
	let mut v1109: R<2>;
	let mut v1112: R<1>;
	let mut v1116: R<2>;
	let mut v1119: R<1>;
	let mut v1123: R<2>;
	let mut v1126: R<1>;
	let mut v1130: R<2>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1135: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1150: R<1>;
	let mut v1151: R<1>;
	let mut v1152: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1172: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: bool;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: bool;
	let mut v1092: R<1>;
	let mut v1183: R<1>;
	'b5: {
		v22 = k;
		v23 = (*cx.argv.add(0) as u64);
		v24 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(14) as *const u32).read_unaligned();
		v43 = R([vdupq_n_u32(0); 1]);
		v66 = false;
		v68 = (((v23 as u64)) as *const u32).read_unaligned();
		v70 = (((v23.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v72 = (((v23.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v74 = (((v23.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v77 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v81 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v77 >= v81)) {
				return;
			} else {
				v86 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v91 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v86 >= v91)) {
					return;
				} else {
					v95 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v100 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v95 >= v100)) {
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
	v105 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v106 = iota(cx.lid0);
	v107 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v108 = and_r(v106, splat(0xffff));
	v111 = v105.wrapping_mul(((((v107 as u16)) as u32)));
	v113 = add_r(splat(v111 as u32), v108);
	v115 = (((v24.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v116 = v68.checked_div(v70).unwrap_or(0);
	v117 = { let w0 = words1(v113); let w1 = words1(splat(v116 as u32)); let mut _o = [0u32; 16]; let mut _m = bits(&v22); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v119 = sub_r(v113, mul_r(v117, splat(v116 as u32)));
	v120 = cge_r(v113, splat(v68 as u32));
	v123 = orr_r(v120, cge_r(v119, splat(v115 as u32)));
	v124 = and_r(v22, v123);
	v125 = bic_r(v22, v124);
	v126 = any(&v125);
	if v126 {
		'b14: {
			v129 = add_r(mul_r(v119, splat(v70 as u32)), v117);
			v130 = (v72 <= 8u32);
			if ((0u32 < v72)) {
				v135 = id68a1e9313477193(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(0u64), v119);
				v138 = v135;
				break 'b14;
			} else {
				v138 = splat(0u32 as u32);
				break 'b14;
			}
		}
		'b17: {
			if ((1u32 < v72)) {
				v142 = id68a1e9313477193(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(32u64), v119);
				v145 = v142;
				break 'b17;
			} else {
				v145 = splat(0u32 as u32);
				break 'b17;
			}
		}
		'b20: {
			if ((2u32 < v72)) {
				v149 = id68a1e9313477193(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(64u64), v119);
				v152 = v149;
				break 'b20;
			} else {
				v152 = splat(0u32 as u32);
				break 'b20;
			}
		}
		'b23: {
			if ((3u32 < v72)) {
				v156 = id68a1e9313477193(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(96u64), v119);
				v159 = v156;
				break 'b23;
			} else {
				v159 = splat(0u32 as u32);
				break 'b23;
			}
		}
		'b26: {
			if ((4u32 < v72)) {
				v163 = id68a1e9313477193(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(128u64), v119);
				v166 = v163;
				break 'b26;
			} else {
				v166 = splat(0u32 as u32);
				break 'b26;
			}
		}
		'b29: {
			if ((5u32 < v72)) {
				v170 = id68a1e9313477193(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(160u64), v119);
				v173 = v170;
				break 'b29;
			} else {
				v173 = splat(0u32 as u32);
				break 'b29;
			}
		}
		'b32: {
			if ((6u32 < v72)) {
				v177 = id68a1e9313477193(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(192u64), v119);
				v180 = v177;
				break 'b32;
			} else {
				v180 = splat(0u32 as u32);
				break 'b32;
			}
		}
		'b35: {
			if ((7u32 < v72)) {
				v184 = id68a1e9313477193(cx, fp.wrapping_add(29184), v125, v24.wrapping_add(224u64), v119);
				v187 = v184;
				break 'b35;
			} else {
				v187 = splat(0u32 as u32);
				break 'b35;
			}
		}
		'b38: {
			if v130 {
				v197 = bsl_r(v125, clt_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(orr_r(v138, v145), v152), v159), v166), v173), v180), v187), splat(256u32 as u32)), splat(if v130 { u32::MAX } else { 0 }));
				v200 = v197;
				break 'b38;
			} else {
				v200 = splat(if v130 { u32::MAX } else { 0 });
				break 'b38;
			}
		}
		'b41: {
			v201 = v200;
			v202 = and_r(v125, v201);
			v203 = bic_r(v125, v201);
			v204 = any(&v202);
			if v204 {
				v207 = orr_r(v138, R([{ let r = 0usize; vshlq_u32(v145.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
				v209 = orr_r(v207, R([{ let r = 0usize; vshlq_u32(v152.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v212 = bsl_r(v202, orr_r(v209, R([{ let r = 0usize; vshlq_u32(v159.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v214 = orr_r(v166, R([{ let r = 0usize; vshlq_u32(v173.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
				v216 = orr_r(v214, R([{ let r = 0usize; vshlq_u32(v180.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
				v219 = bsl_r(v202, orr_r(v216, R([{ let r = 0usize; vshlq_u32(v187.0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				(v222, v223) = (v212, v219);
				break 'b41;
			} else {
				(v222, v223) = (splat(0u32 as u32), splat(0u32 as u32));
				break 'b41;
			}
		}
		'b46: {
			v224 = any(&v203);
			if v224 {
				v228 = bsl_r(v203, orr_r(v138, R([{ let r = 0usize; vshlq_u32(v145.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v231 = bsl_r(v203, orr_r(v152, R([{ let r = 0usize; vshlq_u32(v159.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v234 = bsl_r(v203, orr_r(v166, R([{ let r = 0usize; vshlq_u32(v173.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				v237 = bsl_r(v203, orr_r(v180, R([{ let r = 0usize; vshlq_u32(v187.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
				if ((!v130)) {
					'b51: {
						if ((8u32 < v72)) {
							v263 = id68a1e9313477193(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(256u64), v119);
							v266 = v263;
							break 'b51;
						} else {
							v266 = splat(0u32 as u32);
							break 'b51;
						}
					}
					'b60: {
						if ((9u32 < v72)) {
							v270 = id68a1e9313477193(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(288u64), v119);
							v273 = v270;
							break 'b60;
						} else {
							v273 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b75: {
						if ((10u32 < v72)) {
							v277 = id68a1e9313477193(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(320u64), v119);
							v280 = v277;
							break 'b75;
						} else {
							v280 = splat(0u32 as u32);
							break 'b75;
						}
					}
					'b90: {
						if ((11u32 < v72)) {
							v284 = id68a1e9313477193(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(352u64), v119);
							v287 = v284;
							break 'b90;
						} else {
							v287 = splat(0u32 as u32);
							break 'b90;
						}
					}
					'b109: {
						if ((12u32 < v72)) {
							v291 = id68a1e9313477193(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(384u64), v119);
							v294 = v291;
							break 'b109;
						} else {
							v294 = splat(0u32 as u32);
							break 'b109;
						}
					}
					'b134: {
						if ((13u32 < v72)) {
							v298 = id68a1e9313477193(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(416u64), v119);
							v301 = v298;
							break 'b134;
						} else {
							v301 = splat(0u32 as u32);
							break 'b134;
						}
					}
					'b161: {
						if ((14u32 < v72)) {
							v305 = id68a1e9313477193(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(448u64), v119);
							v308 = v305;
							break 'b161;
						} else {
							v308 = splat(0u32 as u32);
							break 'b161;
						}
					}
					'b185: {
						if ((15u32 < v72)) {
							v312 = id68a1e9313477193(cx, fp.wrapping_add(29184), v203, v24.wrapping_add(480u64), v119);
							v315 = v312;
							break 'b185;
						} else {
							v315 = splat(0u32 as u32);
							break 'b185;
						}
					}
					v318 = bsl_r(v203, orr_r(v266, R([{ let r = 0usize; vshlq_u32(v273.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v321 = bsl_r(v203, orr_r(v280, R([{ let r = 0usize; vshlq_u32(v287.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v324 = bsl_r(v203, orr_r(v294, R([{ let r = 0usize; vshlq_u32(v301.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					v327 = bsl_r(v203, orr_r(v308, R([{ let r = 0usize; vshlq_u32(v315.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])), splat(0u32 as u32));
					(v241, v242, v243, v244, v245, v246, v247, v248) = (v228, v231, v234, v237, v318, v321, v324, v327);
					break 'b46;
				} else {
					(v241, v242, v243, v244, v245, v246, v247, v248) = (v228, v231, v234, v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b46;
				}
			} else {
				(v241, v242, v243, v244, v245, v246, v247, v248) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				break 'b46;
			}
		}
		'b53: {
			v252 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v117.0[r], v125.0[r]) }]);
			v253 = add_r(v117, splat(1u32 as u32));
			v257 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v31 as u64))) as *const u32, v253.0[r], v125.0[r]) }]);
			if v204 {
				(v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346, v347) = (v202, v252, v43, splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(if v66 { u32::MAX } else { 0 }), splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()), splat(if false { u32::MAX } else { 0 }));
				'l52: loop {
					'b63: {
						v348 = any(&v334);
						if v348 {
							v356 = add_r(v335, splat(4u32 as u32));
							v358 = cle_r(v356, v257);
							v359 = and_r(v334, v358);
							v360 = any(&v359);
							if v360 {
								v364 = mul64(cat_w(v335, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v366 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v335.0[r], v359.0[r]) }]);
								v367 = add_r(v335, splat(1u32 as u32));
								v369 = mul64(cat_w(v367, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v371 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v367.0[r], v359.0[r]) }]);
								v372 = add_r(v335, splat(2u32 as u32));
								v374 = mul64(cat_w(v372, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v376 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v372.0[r], v359.0[r]) }]);
								v377 = add_r(v335, splat(3u32 as u32));
								v379 = mul64(cat_w(v377, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v381 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v377.0[r], v359.0[r]) }]);
								(v384, v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v359, splat(0u32 as u32), v366, v371, v376, v381, v337, v338, v339, v340);
								'l68: loop {
									'b86: {
										v394 = any(&v384);
										if v394 {
											'b91: {
												v407 = (words1(clt_r(v385, splat(v74 as u32)))[first(&v384) & 15] != 0);
												if v407 {
													v411 = bsl_r(v384, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v386.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v407 { u32::MAX } else { 0 }));
													v414 = v411;
													break 'b91;
												} else {
													v414 = splat(if v407 { u32::MAX } else { 0 });
													break 'b91;
												}
											}
											v416 = and_r(v414, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v387.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v418 = and_r(v416, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v388.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v421 = and_r(v418, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v389.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
											v422 = and_r(v384, v421);
											v423 = any(&v422);
											if v423 {
												'b123: {
													v426 = mul_r(v386, splat(2u32 as u32));
													v428 = mul64(cat_w(v426, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v430 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v422, v426), 8);
													v431 = v29.wrapping_add(8u64);
													v433 = ld_u64((0u64.wrapping_add((v431 as u64))) as *const u8, ix_on(v422, v426), 8);
													v434 = lo::<1, 2>(v430);
													v436 = lo::<1, 2>(shr64(v430, (32u64 as u32) % 64));
													v437 = and_r(v434, splat(65535u32 as u32));
													v438 = R([{ let r = 0usize; vshlq_u32(v434.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
													v440 = clt_r(v437, splat(4u32 as u32));
													v441 = bic_r(v422, v440);
													v442 = bsl_r(v441, v223, v222);
													v446 = and_r(R([{ let r = 0usize; vshlq_u32(v442.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v437, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
													v448 = clt_r(v438, splat(2u32 as u32));
													v449 = and_r(v422, v448);
													v450 = bic_r(v422, v448);
													v452 = ceq_r(v438, splat(1u32 as u32));
													v453 = bic_r(v449, v452);
													v455 = and_r(clt_r(v446, v436), splat(1));
													v460 = bsl_r(v449, cne_r(bsl_r(v453, and_r(ceq_r(v446, v436), splat(1)), v455), R([vdupq_n_u32(0); 1])), v390);
													v461 = any(&v450);
													if v461 {
														v467 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v436, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v469 = and_r(v446, splat(0xffff));
														v470 = clt_r(v469, splat(512u32 as u32));
														v471 = v470;
														v472 = and_r(v450, v471);
														v477 = lda_u32(add64(v467, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v469.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v472);
														v483 = bsl_r(v450, and_r(v470, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v477.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v469, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v460);
														v486 = v483;
														break 'b123;
													} else {
														v486 = v460;
														break 'b123;
													}
												}
												'b148: {
													v487 = v486;
													v488 = bic_r(v422, v487);
													v489 = lo::<1, 2>(v433);
													v494 = bsl_r(v422, bsl_r(v488, (lo::<1, 2>(shr64(v433, (32u64 as u32) % 64))), v489), v386);
													v496 = mul_r(v387, splat(2u32 as u32));
													v498 = mul64(cat_w(v496, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v500 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v422, v496), 8);
													v502 = ld_u64((0u64.wrapping_add((v431 as u64))) as *const u8, ix_on(v422, v496), 8);
													v503 = lo::<1, 2>(v500);
													v505 = lo::<1, 2>(shr64(v500, (32u64 as u32) % 64));
													v506 = and_r(v503, splat(65535u32 as u32));
													v507 = R([{ let r = 0usize; vshlq_u32(v503.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
													v509 = clt_r(v506, splat(4u32 as u32));
													v510 = bic_r(v422, v509);
													v511 = bsl_r(v510, v223, v222);
													v515 = and_r(R([{ let r = 0usize; vshlq_u32(v511.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v506, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
													v517 = clt_r(v507, splat(2u32 as u32));
													v518 = and_r(v422, v517);
													v519 = bic_r(v422, v517);
													v521 = ceq_r(v507, splat(1u32 as u32));
													v522 = bic_r(v518, v521);
													v524 = and_r(clt_r(v515, v505), splat(1));
													v529 = bsl_r(v518, cne_r(bsl_r(v522, and_r(ceq_r(v515, v505), splat(1)), v524), R([vdupq_n_u32(0); 1])), v391);
													v530 = any(&v519);
													if v530 {
														v535 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v505, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v537 = and_r(v515, splat(0xffff));
														v538 = clt_r(v537, splat(512u32 as u32));
														v539 = v538;
														v540 = and_r(v519, v539);
														v545 = lda_u32(add64(v535, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v537.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v540);
														v551 = bsl_r(v519, and_r(v538, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v545.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v537, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v529);
														v554 = v551;
														break 'b148;
													} else {
														v554 = v529;
														break 'b148;
													}
												}
												'b177: {
													v555 = v554;
													v556 = bic_r(v422, v555);
													v557 = lo::<1, 2>(v502);
													v562 = bsl_r(v422, bsl_r(v556, (lo::<1, 2>(shr64(v502, (32u64 as u32) % 64))), v557), v387);
													v564 = mul_r(v388, splat(2u32 as u32));
													v566 = mul64(cat_w(v564, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v568 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v422, v564), 8);
													v570 = ld_u64((0u64.wrapping_add((v431 as u64))) as *const u8, ix_on(v422, v564), 8);
													v571 = lo::<1, 2>(v568);
													v573 = lo::<1, 2>(shr64(v568, (32u64 as u32) % 64));
													v574 = and_r(v571, splat(65535u32 as u32));
													v575 = R([{ let r = 0usize; vshlq_u32(v571.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
													v577 = clt_r(v574, splat(4u32 as u32));
													v578 = bic_r(v422, v577);
													v579 = bsl_r(v578, v223, v222);
													v583 = and_r(R([{ let r = 0usize; vshlq_u32(v579.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v574, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
													v585 = clt_r(v575, splat(2u32 as u32));
													v586 = and_r(v422, v585);
													v587 = bic_r(v422, v585);
													v589 = ceq_r(v575, splat(1u32 as u32));
													v590 = bic_r(v586, v589);
													v592 = and_r(clt_r(v583, v573), splat(1));
													v597 = bsl_r(v586, cne_r(bsl_r(v590, and_r(ceq_r(v583, v573), splat(1)), v592), R([vdupq_n_u32(0); 1])), v392);
													v598 = any(&v587);
													if v598 {
														v603 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v573, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v605 = and_r(v583, splat(0xffff));
														v606 = clt_r(v605, splat(512u32 as u32));
														v607 = v606;
														v608 = and_r(v587, v607);
														v613 = lda_u32(add64(v603, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v605.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v608);
														v619 = bsl_r(v587, and_r(v606, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v613.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v605, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v597);
														v622 = v619;
														break 'b177;
													} else {
														v622 = v597;
														break 'b177;
													}
												}
												'b194: {
													v623 = v622;
													v624 = bic_r(v422, v623);
													v625 = lo::<1, 2>(v570);
													v630 = bsl_r(v422, bsl_r(v624, (lo::<1, 2>(shr64(v570, (32u64 as u32) % 64))), v625), v388);
													v632 = mul_r(v389, splat(2u32 as u32));
													v634 = mul64(cat_w(v632, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
													v636 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v422, v632), 8);
													v638 = ld_u64((0u64.wrapping_add((v431 as u64))) as *const u8, ix_on(v422, v632), 8);
													v639 = lo::<1, 2>(v636);
													v641 = lo::<1, 2>(shr64(v636, (32u64 as u32) % 64));
													v642 = and_r(v639, splat(65535u32 as u32));
													v643 = R([{ let r = 0usize; vshlq_u32(v639.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
													v645 = clt_r(v642, splat(4u32 as u32));
													v646 = bic_r(v422, v645);
													v647 = bsl_r(v646, v223, v222);
													v651 = and_r(R([{ let r = 0usize; vshlq_u32(v647.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v642, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
													v653 = clt_r(v643, splat(2u32 as u32));
													v654 = and_r(v422, v653);
													v655 = bic_r(v422, v653);
													v657 = ceq_r(v643, splat(1u32 as u32));
													v658 = bic_r(v654, v657);
													v660 = and_r(clt_r(v651, v641), splat(1));
													v665 = bsl_r(v654, cne_r(bsl_r(v658, and_r(ceq_r(v651, v641), splat(1)), v660), R([vdupq_n_u32(0); 1])), v393);
													v666 = any(&v655);
													if v666 {
														v671 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v641, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v673 = and_r(v651, splat(0xffff));
														v674 = clt_r(v673, splat(512u32 as u32));
														v675 = v674;
														v676 = and_r(v655, v675);
														v681 = lda_u32(add64(v671, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v673.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v676);
														v687 = bsl_r(v655, and_r(v674, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v681.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v673, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v665);
														v690 = v687;
														break 'b194;
													} else {
														v690 = v665;
														break 'b194;
													}
												}
												v691 = v690;
												v692 = bic_r(v422, v691);
												v693 = lo::<1, 2>(v638);
												v698 = bsl_r(v422, bsl_r(v692, (lo::<1, 2>(shr64(v638, (32u64 as u32) % 64))), v693), v389);
												v699 = bic_r(v422, v124);
												v700 = any(&v699);
												if v700 {
													v703 = bsl_r(v699, add_r(v385, splat(1u32 as u32)), v385);
													(v384, v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v699, v703, v494, v562, v630, v698, v486, v554, v622, v690);
													continue 'l68;
												} else {
													(v396, v397, v398, v399, v400, v401, v402, v403) = (v494, v562, v630, v698, v486, v554, v622, v690);
													break 'b86;
												}
											} else {
												(v396, v397, v398, v399, v400, v401, v402, v403) = (v386, v387, v388, v389, v390, v391, v392, v393);
												break 'b86;
											}
										} else {
											(v396, v397, v398, v399, v400, v401, v402, v403) = (v386, v387, v388, v389, v390, v391, v392, v393);
											break 'b86;
										}
									}
									v404 = bic_r(v359, v124);
									(v706, v707, v708, v709) = (v404, v385, v396, v341);
									'l92: loop {
										'b114: {
											v710 = any(&v706);
											if v710 {
												v715 = clt_r(v707, splat(v74 as u32));
												v718 = and_r(v715, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v708.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
												v719 = and_r(v706, v718);
												v720 = any(&v719);
												if v720 {
													'b137: {
														v724 = mul_r(v708, splat(2u32 as u32));
														v726 = mul64(cat_w(v724, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v728 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v719, v724), 8);
														v729 = v29.wrapping_add(8u64);
														v731 = ld_u64((0u64.wrapping_add((v729 as u64))) as *const u8, ix_on(v719, v724), 8);
														v732 = lo::<1, 2>(v728);
														v734 = lo::<1, 2>(shr64(v728, (32u64 as u32) % 64));
														v735 = and_r(v732, splat(65535u32 as u32));
														v736 = R([{ let r = 0usize; vshlq_u32(v732.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														v738 = clt_r(v735, splat(4u32 as u32));
														v739 = bic_r(v719, v738);
														v740 = bsl_r(v739, v223, v222);
														v744 = and_r(R([{ let r = 0usize; vshlq_u32(v740.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v735, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
														v746 = clt_r(v736, splat(2u32 as u32));
														v747 = and_r(v719, v746);
														v748 = bic_r(v719, v746);
														v750 = ceq_r(v736, splat(1u32 as u32));
														v751 = bic_r(v747, v750);
														v753 = and_r(clt_r(v744, v734), splat(1));
														v758 = bsl_r(v747, cne_r(bsl_r(v751, and_r(ceq_r(v744, v734), splat(1)), v753), R([vdupq_n_u32(0); 1])), v709);
														v759 = any(&v748);
														if v759 {
															v765 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v734, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v767 = and_r(v744, splat(0xffff));
															v768 = clt_r(v767, splat(512u32 as u32));
															v769 = v768;
															v770 = and_r(v748, v769);
															v775 = lda_u32(add64(v765, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v767.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v770);
															v781 = bsl_r(v748, and_r(v768, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v775.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v767, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v758);
															v784 = v781;
															break 'b137;
														} else {
															v784 = v758;
															break 'b137;
														}
													}
													v785 = v784;
													v786 = bic_r(v719, v785);
													v787 = lo::<1, 2>(v731);
													v792 = bsl_r(v719, bsl_r(v786, (lo::<1, 2>(shr64(v731, (32u64 as u32) % 64))), v787), v708);
													v793 = bic_r(v719, v124);
													v794 = any(&v793);
													if v794 {
														v796 = add_r(v707, splat(1u32 as u32));
														(v706, v707, v708, v709) = (v793, v796, v792, v784);
														continue 'l92;
													} else {
														(v712, v713) = (v792, v784);
														break 'b114;
													}
												} else {
													(v712, v713) = (v708, v709);
													break 'b114;
												}
											} else {
												(v712, v713) = (v708, v709);
												break 'b114;
											}
										}
										(v799, v800, v801, v802) = (v404, v385, v397, v342);
										'l126: loop {
											'b153: {
												v803 = any(&v799);
												if v803 {
													v808 = clt_r(v800, splat(v74 as u32));
													v811 = and_r(v808, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v801.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
													v812 = and_r(v799, v811);
													v813 = any(&v812);
													if v813 {
														'b178: {
															v817 = mul_r(v801, splat(2u32 as u32));
															v819 = mul64(cat_w(v817, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
															v821 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v812, v817), 8);
															v822 = v29.wrapping_add(8u64);
															v824 = ld_u64((0u64.wrapping_add((v822 as u64))) as *const u8, ix_on(v812, v817), 8);
															v825 = lo::<1, 2>(v821);
															v827 = lo::<1, 2>(shr64(v821, (32u64 as u32) % 64));
															v828 = and_r(v825, splat(65535u32 as u32));
															v829 = R([{ let r = 0usize; vshlq_u32(v825.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
															v831 = clt_r(v828, splat(4u32 as u32));
															v832 = bic_r(v812, v831);
															v833 = bsl_r(v832, v223, v222);
															v837 = and_r(R([{ let r = 0usize; vshlq_u32(v833.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v828, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
															v839 = clt_r(v829, splat(2u32 as u32));
															v840 = and_r(v812, v839);
															v841 = bic_r(v812, v839);
															v843 = ceq_r(v829, splat(1u32 as u32));
															v844 = bic_r(v840, v843);
															v846 = and_r(clt_r(v837, v827), splat(1));
															v851 = bsl_r(v840, cne_r(bsl_r(v844, and_r(ceq_r(v837, v827), splat(1)), v846), R([vdupq_n_u32(0); 1])), v802);
															v852 = any(&v841);
															if v852 {
																v858 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v827, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v860 = and_r(v837, splat(0xffff));
																v861 = clt_r(v860, splat(512u32 as u32));
																v862 = v861;
																v863 = and_r(v841, v862);
																v868 = lda_u32(add64(v858, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v860.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v863);
																v874 = bsl_r(v841, and_r(v861, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v868.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v860, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v851);
																v877 = v874;
																break 'b178;
															} else {
																v877 = v851;
																break 'b178;
															}
														}
														v878 = v877;
														v879 = bic_r(v812, v878);
														v880 = lo::<1, 2>(v824);
														v885 = bsl_r(v812, bsl_r(v879, (lo::<1, 2>(shr64(v824, (32u64 as u32) % 64))), v880), v801);
														v886 = bic_r(v812, v124);
														v887 = any(&v886);
														if v887 {
															v889 = add_r(v800, splat(1u32 as u32));
															(v799, v800, v801, v802) = (v886, v889, v885, v877);
															continue 'l126;
														} else {
															(v805, v806) = (v885, v877);
															break 'b153;
														}
													} else {
														(v805, v806) = (v801, v802);
														break 'b153;
													}
												} else {
													(v805, v806) = (v801, v802);
													break 'b153;
												}
											}
											(v892, v893, v894, v895) = (v404, v385, v398, v343);
											'l166: loop {
												'b192: {
													v896 = any(&v892);
													if v896 {
														v901 = clt_r(v893, splat(v74 as u32));
														v904 = and_r(v901, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v894.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v905 = and_r(v892, v904);
														v906 = any(&v905);
														if v906 {
															'b202: {
																v910 = mul_r(v894, splat(2u32 as u32));
																v912 = mul64(cat_w(v910, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
																v914 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v905, v910), 8);
																v915 = v29.wrapping_add(8u64);
																v917 = ld_u64((0u64.wrapping_add((v915 as u64))) as *const u8, ix_on(v905, v910), 8);
																v918 = lo::<1, 2>(v914);
																v920 = lo::<1, 2>(shr64(v914, (32u64 as u32) % 64));
																v921 = and_r(v918, splat(65535u32 as u32));
																v922 = R([{ let r = 0usize; vshlq_u32(v918.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
																v924 = clt_r(v921, splat(4u32 as u32));
																v925 = bic_r(v905, v924);
																v926 = bsl_r(v925, v223, v222);
																v930 = and_r(R([{ let r = 0usize; vshlq_u32(v926.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v921, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
																v932 = clt_r(v922, splat(2u32 as u32));
																v933 = and_r(v905, v932);
																v934 = bic_r(v905, v932);
																v936 = ceq_r(v922, splat(1u32 as u32));
																v937 = bic_r(v933, v936);
																v939 = and_r(clt_r(v930, v920), splat(1));
																v944 = bsl_r(v933, cne_r(bsl_r(v937, and_r(ceq_r(v930, v920), splat(1)), v939), R([vdupq_n_u32(0); 1])), v895);
																v945 = any(&v934);
																if v945 {
																	v951 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v920, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																	v953 = and_r(v930, splat(0xffff));
																	v954 = clt_r(v953, splat(512u32 as u32));
																	v955 = v954;
																	v956 = and_r(v934, v955);
																	v961 = lda_u32(add64(v951, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v953.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v956);
																	v967 = bsl_r(v934, and_r(v954, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v961.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v953, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v944);
																	v970 = v967;
																	break 'b202;
																} else {
																	v970 = v944;
																	break 'b202;
																}
															}
															v971 = v970;
															v972 = bic_r(v905, v971);
															v973 = lo::<1, 2>(v917);
															v978 = bsl_r(v905, bsl_r(v972, (lo::<1, 2>(shr64(v917, (32u64 as u32) % 64))), v973), v894);
															v979 = bic_r(v905, v124);
															v980 = any(&v979);
															if v980 {
																v982 = add_r(v893, splat(1u32 as u32));
																(v892, v893, v894, v895) = (v979, v982, v978, v970);
																continue 'l166;
															} else {
																(v898, v899) = (v978, v970);
																break 'b192;
															}
														} else {
															(v898, v899) = (v894, v895);
															break 'b192;
														}
													} else {
														(v898, v899) = (v894, v895);
														break 'b192;
													}
												}
												(v985, v986, v987, v988) = (v404, v385, v399, v344);
												'l197: loop {
													'b209: {
														v989 = any(&v985);
														if v989 {
															v1011 = clt_r(v986, splat(v74 as u32));
															v1014 = and_r(v1011, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v987.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
															v1015 = and_r(v985, v1014);
															v1016 = any(&v1015);
															if v1016 {
																'b214: {
																	v1020 = mul_r(v987, splat(2u32 as u32));
																	v1022 = mul64(cat_w(v1020, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
																	v1024 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1015, v1020), 8);
																	v1025 = v29.wrapping_add(8u64);
																	v1027 = ld_u64((0u64.wrapping_add((v1025 as u64))) as *const u8, ix_on(v1015, v1020), 8);
																	v1028 = lo::<1, 2>(v1024);
																	v1030 = lo::<1, 2>(shr64(v1024, (32u64 as u32) % 64));
																	v1031 = and_r(v1028, splat(65535u32 as u32));
																	v1032 = R([{ let r = 0usize; vshlq_u32(v1028.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
																	v1034 = clt_r(v1031, splat(4u32 as u32));
																	v1035 = bic_r(v1015, v1034);
																	v1036 = bsl_r(v1035, v223, v222);
																	v1040 = and_r(R([{ let r = 0usize; vshlq_u32(v1036.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v1031, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
																	v1042 = clt_r(v1032, splat(2u32 as u32));
																	v1043 = and_r(v1015, v1042);
																	v1044 = bic_r(v1015, v1042);
																	v1046 = ceq_r(v1032, splat(1u32 as u32));
																	v1047 = bic_r(v1043, v1046);
																	v1049 = and_r(clt_r(v1040, v1030), splat(1));
																	v1054 = bsl_r(v1043, cne_r(bsl_r(v1047, and_r(ceq_r(v1040, v1030), splat(1)), v1049), R([vdupq_n_u32(0); 1])), v988);
																	v1055 = any(&v1044);
																	if v1055 {
																		v1061 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1030, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v1063 = and_r(v1040, splat(0xffff));
																		v1064 = clt_r(v1063, splat(512u32 as u32));
																		v1065 = v1064;
																		v1066 = and_r(v1044, v1065);
																		v1071 = lda_u32(add64(v1061, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v1063.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1066);
																		v1077 = bsl_r(v1044, and_r(v1064, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v1071.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1063, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v1054);
																		v1080 = v1077;
																		break 'b214;
																	} else {
																		v1080 = v1054;
																		break 'b214;
																	}
																}
																v1081 = v1080;
																v1082 = bic_r(v1015, v1081);
																v1083 = lo::<1, 2>(v1027);
																v1088 = bsl_r(v1015, bsl_r(v1082, (lo::<1, 2>(shr64(v1027, (32u64 as u32) % 64))), v1083), v987);
																v1089 = bic_r(v1015, v124);
																v1090 = any(&v1089);
																if v1090 {
																	v1092 = add_r(v986, splat(1u32 as u32));
																	(v985, v986, v987, v988) = (v1089, v1092, v1088, v1080);
																	continue 'l197;
																} else {
																	(v991, v992) = (v1088, v1080);
																	break 'b209;
																}
															} else {
																(v991, v992) = (v987, v988);
																break 'b209;
															}
														} else {
															(v991, v992) = (v987, v988);
															break 'b209;
														}
													}
													'b215: {
														v993 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v712.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
														v995 = orr_r(v993, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v805.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v997 = orr_r(v995, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v898.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v1000 = orr_r(v997, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v991.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
														v1001 = and_r(v404, v1000);
														v1002 = f32::from_bits(2143289344u32 as u32);
														v1003 = bsl_r(v1001, splat(v1002.to_bits()), v345);
														v1004 = bsl_r(v1001, splat(v1002.to_bits()), v346);
														v1005 = bsl_r(v1001, splat(if true { u32::MAX } else { 0 }), v347);
														v1006 = orr_r(v336, v1001);
														v1007 = bic_r(v404, v1006);
														v1008 = bic_r(v1007, v124);
														v1009 = any(&v1008);
														if v1009 {
															v1096 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v335.0[r], v1008.0[r]) }]);
															v1098 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v367.0[r], v1008.0[r]) }]);
															v1100 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v372.0[r], v1008.0[r]) }]);
															v1102 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v377.0[r], v1008.0[r]) }]);
															v1105 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v712, splat((1i64 as i32) as u32)));
															v1109 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1008, v1105), 8);
															v1112 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v805, splat((1i64 as i32) as u32)));
															v1116 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1008, v1112), 8);
															v1119 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v898, splat((1i64 as i32) as u32)));
															v1123 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1008, v1119), 8);
															v1126 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v991, splat((1i64 as i32) as u32)));
															v1130 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1008, v1126), 8);
															v1133 = ((lo::<1, 2>(v1109)));
															v1134 = R([{ let r = 0usize; vfmaq_f32_bits(v1096.0[r], v1133.0[r], v1004.0[r]) }]);
															v1135 = bsl_r(v1008, v1134, v1004);
															v1139 = ((lo::<1, 2>(shr64(v1109, (32u64 as u32) % 64))));
															v1140 = R([{ let r = 0usize; vfmaq_f32_bits(v1096.0[r], v1139.0[r], v1003.0[r]) }]);
															v1141 = bsl_r(v1008, v1140, v1003);
															v1144 = ((lo::<1, 2>(v1116)));
															v1145 = R([{ let r = 0usize; vfmaq_f32_bits(v1098.0[r], v1144.0[r], v1135.0[r]) }]);
															v1146 = bsl_r(v1008, v1145, v1004);
															v1150 = ((lo::<1, 2>(shr64(v1116, (32u64 as u32) % 64))));
															v1151 = R([{ let r = 0usize; vfmaq_f32_bits(v1098.0[r], v1150.0[r], v1141.0[r]) }]);
															v1152 = bsl_r(v1008, v1151, v1003);
															v1155 = ((lo::<1, 2>(v1123)));
															v1156 = R([{ let r = 0usize; vfmaq_f32_bits(v1100.0[r], v1155.0[r], v1146.0[r]) }]);
															v1157 = bsl_r(v1008, v1156, v1004);
															v1161 = ((lo::<1, 2>(shr64(v1123, (32u64 as u32) % 64))));
															v1162 = R([{ let r = 0usize; vfmaq_f32_bits(v1100.0[r], v1161.0[r], v1152.0[r]) }]);
															v1163 = bsl_r(v1008, v1162, v1003);
															v1166 = ((lo::<1, 2>(v1130)));
															v1167 = R([{ let r = 0usize; vfmaq_f32_bits(v1102.0[r], v1166.0[r], v1157.0[r]) }]);
															v1168 = bsl_r(v1008, v1167, v1004);
															v1172 = ((lo::<1, 2>(shr64(v1130, (32u64 as u32) % 64))));
															v1173 = R([{ let r = 0usize; vfmaq_f32_bits(v1102.0[r], v1172.0[r], v1163.0[r]) }]);
															v1174 = bsl_r(v1008, v1173, v1003);
															(v1177, v1178) = (v1174, v1168);
															break 'b215;
														} else {
															(v1177, v1178) = (v1003, v1004);
															break 'b215;
														}
													}
													v1179 = bic_r(v359, v1006);
													v1180 = bic_r(v1179, v124);
													v1181 = any(&v1180);
													if v1181 {
														v1183 = bsl_r(v1180, v356, v335);
														(v334, v335, v336, v337, v338, v339, v340, v341, v342, v343, v344, v345, v346, v347) = (v1180, v1183, v1006, v400, v401, v402, v403, v713, v806, v899, v992, v1177, v1178, v1005);
														continue 'l52;
													} else {
														(v350, v351, v352) = (v1005, v1177, v1178);
														break 'b63;
													}
												}
											}
										}
									}
								}
							} else {
								(v350, v351, v352) = (v347, v345, v346);
								break 'b63;
							}
						} else {
							(v350, v351, v352) = (v347, v345, v346);
							break 'b63;
						}
					}
					v353 = bic_r(v202, v124);
					v354 = any(&v353);
					if v354 {
						v1187 = ceq_r(v350, R([vdupq_n_u32(0); 1]));
						v1188 = and_r(v353, v1187);
						v1189 = any(&v1188);
						if v1189 {
							(v1194, v1195, v1196, v1197, v1198, v1199) = (v1188, v335, v43, splat(if v66 { u32::MAX } else { 0 }), v351, v352);
							'l87: loop {
								v1200 = any(&v1194);
								if v1200 {
									v1203 = clt_r(v1195, v257);
									v1204 = and_r(v1194, v1203);
									v1205 = any(&v1204);
									if v1205 {
										v1209 = mul64(cat_w(v1195, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
										v1211 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v1195.0[r], v1204.0[r]) }]);
										(v1214, v1215, v1216, v1217) = (v1204, (0i64 as i32), v1211, v1197);
										'l115: loop {
											'b142: {
												v1218 = any(&v1214);
												if v1218 {
													'b154: {
														v1234 = (v1215 as u32);
														v1235 = (v1234 < v74);
														if v1235 {
															v1239 = bsl_r(v1214, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1216.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(if v1235 { u32::MAX } else { 0 }));
															v1242 = v1239;
															break 'b154;
														} else {
															v1242 = splat(if v1235 { u32::MAX } else { 0 });
															break 'b154;
														}
													}
													v1243 = v1242;
													v1244 = and_r(v1214, v1243);
													v1245 = any(&v1244);
													if v1245 {
														'b193: {
															v1248 = mul_r(v1216, splat(2u32 as u32));
															v1250 = mul64(cat_w(v1248, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
															v1252 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1244, v1248), 8);
															v1253 = v29.wrapping_add(8u64);
															v1255 = ld_u64((0u64.wrapping_add((v1253 as u64))) as *const u8, ix_on(v1244, v1248), 8);
															v1256 = lo::<1, 2>(v1252);
															v1258 = lo::<1, 2>(shr64(v1252, (32u64 as u32) % 64));
															v1259 = and_r(v1256, splat(65535u32 as u32));
															v1260 = R([{ let r = 0usize; vshlq_u32(v1256.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
															v1262 = clt_r(v1259, splat(4u32 as u32));
															v1263 = bic_r(v1244, v1262);
															v1264 = bsl_r(v1263, v223, v222);
															v1268 = and_r(R([{ let r = 0usize; vshlq_u32(v1264.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v1259, splat(3u32 as u32)).0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32));
															v1270 = clt_r(v1260, splat(2u32 as u32));
															v1271 = and_r(v1244, v1270);
															v1272 = bic_r(v1244, v1270);
															v1274 = ceq_r(v1260, splat(1u32 as u32));
															v1275 = bic_r(v1271, v1274);
															v1277 = and_r(clt_r(v1268, v1258), splat(1));
															v1282 = bsl_r(v1271, cne_r(bsl_r(v1275, and_r(ceq_r(v1268, v1258), splat(1)), v1277), R([vdupq_n_u32(0); 1])), v1217);
															v1283 = any(&v1272);
															if v1283 {
																v1289 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1258, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v1291 = and_r(v1268, splat(0xffff));
																v1292 = clt_r(v1291, splat(512u32 as u32));
																v1293 = v1292;
																v1294 = and_r(v1272, v1293);
																v1299 = lda_u32(add64(v1289, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v1291.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1294);
																v1305 = bsl_r(v1272, and_r(v1292, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v1299.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1291, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v1282);
																v1308 = v1305;
																break 'b193;
															} else {
																v1308 = v1282;
																break 'b193;
															}
														}
														v1309 = v1308;
														v1310 = bic_r(v1244, v1309);
														v1311 = lo::<1, 2>(v1255);
														v1316 = bsl_r(v1244, bsl_r(v1310, (lo::<1, 2>(shr64(v1255, (32u64 as u32) % 64))), v1311), v1216);
														v1317 = bic_r(v1244, v124);
														v1318 = any(&v1317);
														if v1318 {
															v1321 = (v1234.wrapping_add(1u32) as i32);
															(v1214, v1215, v1216, v1217) = (v1317, v1321, v1316, v1308);
															continue 'l115;
														} else {
															(v1220, v1221) = (v1316, v1308);
															break 'b142;
														}
													} else {
														(v1220, v1221) = (v1216, v1217);
														break 'b142;
													}
												} else {
													(v1220, v1221) = (v1216, v1217);
													break 'b142;
												}
											}
											'b169: {
												v1222 = bic_r(v1204, v124);
												v1224 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1220.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v1225 = and_r(v1222, v1224);
												v1226 = f32::from_bits(2143289344u32 as u32);
												v1227 = bsl_r(v1225, splat(v1226.to_bits()), v1198);
												v1228 = bsl_r(v1225, splat(v1226.to_bits()), v1199);
												v1229 = orr_r(v1196, v1225);
												v1230 = bic_r(v1222, v1229);
												v1231 = bic_r(v1230, v124);
												v1232 = any(&v1231);
												if v1232 {
													v1327 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v1220, splat((1i64 as i32) as u32)));
													v1329 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v1195.0[r], v1231.0[r]) }]);
													v1330 = v1327;
													v1334 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1231, v1330), 8);
													v1337 = ((lo::<1, 2>(v1334)));
													v1338 = R([{ let r = 0usize; vfmaq_f32_bits(v1329.0[r], v1337.0[r], v1228.0[r]) }]);
													v1339 = bsl_r(v1231, v1338, v1228);
													v1343 = ((lo::<1, 2>(shr64(v1334, (32u64 as u32) % 64))));
													v1344 = R([{ let r = 0usize; vfmaq_f32_bits(v1329.0[r], v1343.0[r], v1227.0[r]) }]);
													v1345 = bsl_r(v1231, v1344, v1227);
													(v1348, v1349) = (v1345, v1339);
													break 'b169;
												} else {
													(v1348, v1349) = (v1227, v1228);
													break 'b169;
												}
											}
											v1350 = bic_r(v1204, v1229);
											v1351 = bic_r(v1350, v124);
											v1352 = any(&v1351);
											if v1352 {
												v1355 = bsl_r(v1351, add_r(v1195, splat(1u32 as u32)), v1195);
												(v1194, v1195, v1196, v1197, v1198, v1199) = (v1351, v1355, v1229, v1221, v1348, v1349);
												continue 'l87;
											} else {
												(v331, v332) = (v1348, v1349);
												break 'b53;
											}
										}
									} else {
										(v331, v332) = (v1198, v1199);
										break 'b53;
									}
								} else {
									(v331, v332) = (v1198, v1199);
									break 'b53;
								}
							}
						} else {
							(v331, v332) = (v351, v352);
							break 'b53;
						}
					} else {
						(v331, v332) = (v351, v352);
						break 'b53;
					}
				}
			} else {
				(v331, v332) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
				break 'b53;
			}
		}
		'b65: {
			if v224 {
				(v1363, v1364, v1365, v1366, v1367, v1368) = (v203, v252, v43, splat(if v66 { u32::MAX } else { 0 }), v331, v332);
				'l64: loop {
					v1369 = any(&v1363);
					if v1369 {
						v1372 = clt_r(v1364, v257);
						v1373 = and_r(v1363, v1372);
						v1374 = any(&v1373);
						if v1374 {
							'b97: {
								v1378 = mul64(cat_w(v1364, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v1380 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v32 as u64))) as *const u32, v1364.0[r], v1373.0[r]) }]);
								if v1374 {
									if ((0u32 < v74)) {
										(v1383, v1384, v1385, v1386, v1387) = (v1373, v1380, v43, v1366, (0i64 as i32));
										'l106: loop {
											'b131: {
												v1389 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v1384.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v1390 = and_r(v1383, v1389);
												v1391 = orr_r(v1385, v1390);
												v1392 = bic_r(v1383, v1391);
												v1393 = bic_r(v1392, v124);
												v1394 = any(&v1393);
												if v1394 {
													'b143: {
														v1409 = mul_r(v1384, splat(2u32 as u32));
														v1411 = mul64(cat_w(v1409, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
														v1413 = ld_u64((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v1393, v1409), 8);
														v1414 = v29.wrapping_add(8u64);
														v1416 = ld_u64((0u64.wrapping_add((v1414 as u64))) as *const u8, ix_on(v1393, v1409), 8);
														v1417 = lo::<1, 2>(v1413);
														v1419 = lo::<1, 2>(shr64(v1413, (32u64 as u32) % 64));
														v1420 = and_r(v1417, splat(65535u32 as u32));
														v1421 = R([{ let r = 0usize; vshlq_u32(v1417.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))) }]);
														if v130 {
															v1427 = R([{ let r = 0usize; vshlq_u32(v1420.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v1431 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1427, splat(0u32 as u32)), splat(1))), v241);
															v1436 = orr_r(v1431, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1427, splat(1u32 as u32)), splat(1))), v242));
															v1441 = orr_r(v1436, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1427, splat(2u32 as u32)), splat(1))), v243));
															v1446 = orr_r(v1441, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1427, splat(3u32 as u32)), splat(1))), v244));
															v1450 = and_r(R([{ let r = 0usize; vshlq_u32(v1446.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v1420, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v1497 = v1450;
															break 'b143;
														} else {
															v1452 = R([{ let r = 0usize; vshlq_u32(v1420.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]);
															v1456 = and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1452, splat(0u32 as u32)), splat(1))), v241);
															v1461 = orr_r(v1456, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1452, splat(1u32 as u32)), splat(1))), v242));
															v1466 = orr_r(v1461, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1452, splat(2u32 as u32)), splat(1))), v243));
															v1471 = orr_r(v1466, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1452, splat(3u32 as u32)), splat(1))), v244));
															v1476 = orr_r(v1471, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1452, splat(4u32 as u32)), splat(1))), v245));
															v1481 = orr_r(v1476, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1452, splat(5u32 as u32)), splat(1))), v246));
															v1486 = orr_r(v1481, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1452, splat(6u32 as u32)), splat(1))), v247));
															v1491 = orr_r(v1486, and_r(sub_r(R([vdupq_n_u32(0); 1]), and_r(ceq_r(v1452, splat(7u32 as u32)), splat(1))), v248));
															v1495 = and_r(R([{ let r = 0usize; vshlq_u32(v1491.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(R([{ let r = 0usize; vshlq_u32(and_r(v1420, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]).0[r], vdupq_n_u32(31))))) }]), splat(65535u32 as u32));
															v1497 = v1495;
															break 'b143;
														}
													}
													'b172: {
														v1499 = ceq_r(v1421, splat(1u32 as u32));
														v1500 = and_r(v1393, v1499);
														v1501 = bic_r(v1393, v1499);
														v1503 = bsl_r(v1500, clt_r(v1497, v1419), v1386);
														v1504 = any(&v1501);
														if v1504 {
															v1507 = ceq_r(v1421, splat(0u32 as u32));
															v1508 = and_r(v1501, v1507);
															v1509 = bic_r(v1501, v1507);
															v1511 = bsl_r(v1508, ceq_r(v1497, v1419), v1503);
															v1512 = any(&v1509);
															if v1512 {
																v1528 = add64(splat64(v30 as u64), mul64(cat_w(mul_r(v1419, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v1530 = and_r(v1497, splat(0xffff));
																v1531 = clt_r(v1530, splat(512u32 as u32));
																v1532 = v1531;
																v1533 = and_r(v1509, v1532);
																v1538 = lda_u32(add64(v1528, mul64(cat_w(R([{ let r = 0usize; vshlq_u32(v1530.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v1533);
																v1544 = bsl_r(v1509, and_r(v1531, cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v1538.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v1530, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32))), v1511);
																v1515 = v1544;
																break 'b172;
															} else {
																v1515 = v1511;
																break 'b172;
															}
														} else {
															v1515 = v1503;
															break 'b172;
														}
													}
													v1516 = v1515;
													v1517 = bic_r(v1393, v1516);
													v1518 = lo::<1, 2>(v1416);
													v1523 = bsl_r(v1393, bsl_r(v1517, (lo::<1, 2>(shr64(v1416, (32u64 as u32) % 64))), v1518), v1384);
													(v1424, v1425) = (v1523, v1515);
													break 'b131;
												} else {
													(v1424, v1425) = (v1384, v1386);
													break 'b131;
												}
											}
											if v1394 {
												v1549 = ((((v1387 as u32)).wrapping_add(1u32)) as i32);
												if v1394 {
													if ((((v1549 as u32)) < v74)) {
														(v1383, v1384, v1385, v1386, v1387) = (v1393, v1424, v1391, v1425, v1549);
														continue 'l106;
													} else {
														(v1396, v1397) = (v1424, v1425);
														break 'b97;
													}
												} else {
													(v1396, v1397) = (v1424, v1425);
													break 'b97;
												}
											} else {
												(v1396, v1397) = (v1424, v1425);
												break 'b97;
											}
										}
									} else {
										(v1396, v1397) = (v1380, v1366);
										break 'b97;
									}
								} else {
									(v1396, v1397) = (v1380, v1366);
									break 'b97;
								}
							}
							'b120: {
								v1398 = bic_r(v1373, v124);
								v1399 = any(&v1398);
								if v1399 {
									v1559 = R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v1396.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v1560 = and_r(v1398, v1559);
									v1561 = f32::from_bits(2143289344u32 as u32);
									v1562 = bsl_r(v1560, splat(v1561.to_bits()), v1367);
									v1563 = bsl_r(v1560, splat(v1561.to_bits()), v1368);
									v1564 = orr_r(v1365, v1560);
									v1565 = bic_r(v1398, v1564);
									v1566 = bic_r(v1565, v124);
									v1567 = any(&v1566);
									if v1567 {
										v1580 = sub_r(R([vdupq_n_u32(0); 1]), add_r(v1396, splat((1i64 as i32) as u32)));
										v1582 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v33 as u64))) as *const u32, v1364.0[r], v1566.0[r]) }]);
										v1583 = v1580;
										v1587 = ld_u64((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v1566, v1583), 8);
										v1590 = ((lo::<1, 2>(v1587)));
										v1591 = R([{ let r = 0usize; vfmaq_f32_bits(v1582.0[r], v1590.0[r], v1563.0[r]) }]);
										v1592 = bsl_r(v1566, v1591, v1563);
										v1596 = ((lo::<1, 2>(shr64(v1587, (32u64 as u32) % 64))));
										v1597 = R([{ let r = 0usize; vfmaq_f32_bits(v1582.0[r], v1596.0[r], v1562.0[r]) }]);
										v1598 = bsl_r(v1566, v1597, v1562);
										(v1570, v1571, v1572) = (v1564, v1598, v1592);
										break 'b120;
									} else {
										(v1570, v1571, v1572) = (v1564, v1562, v1563);
										break 'b120;
									}
								} else {
									(v1570, v1571, v1572) = (v1365, v1367, v1368);
									break 'b120;
								}
							}
							v1573 = bic_r(v1373, v1570);
							v1574 = bic_r(v1573, v124);
							v1575 = any(&v1574);
							if v1575 {
								v1601 = add_r(v1364, splat(1u32 as u32));
								(v1363, v1364, v1365, v1366, v1367, v1368) = (v1574, v1601, v1570, v1397, v1571, v1572);
								continue 'l64;
							} else {
								(v1360, v1361) = (v1572, v1571);
								break 'b65;
							}
						} else {
							(v1360, v1361) = (v1368, v1367);
							break 'b65;
						}
					} else {
						(v1360, v1361) = (v1368, v1367);
						break 'b65;
					}
				}
			} else {
				(v1360, v1361) = (v332, v331);
				break 'b65;
			}
		}
		if v126 {
			v1604 = mul_r(splat(2u32 as u32), v129);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v1360, v1604, v125); for r in 0..1 { scatter_u32((0u64.wrapping_add((v35 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v1609 = add_r(v1604, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v1361, v1609, v125); for r in 0..1 { scatter_u32((0u64.wrapping_add((v35 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}

/// `rootWeightsBatchKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie04966764e808283(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i9c817c18cb6238f1(cx, st),
		1 => iaa58d77dbb2f7b82(cx, st),
		_ => 4294967295,
	}
}

