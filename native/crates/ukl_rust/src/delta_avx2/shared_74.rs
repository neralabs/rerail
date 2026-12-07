//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `probe_built`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeac9ccc7c5ef045(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v32: R<2>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v42: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<1>;
	'b3: {
		v2 = k;
		v94 = fla((fp as u64).wrapping_add(0), 4);
		v95 = (fp as u64).wrapping_add(0);
		v96 = a4.wrapping_sub(v95);
		v97 = add64(v94, splat64(v96 as u64));
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v15 = 0u32;
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v2, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i2fd68d1bb845717c(cx, fp.wrapping_add(12800), v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = fla((fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 7] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									ibf8242a6f9f59cd7(cx, fp.wrapping_add(12800), v46, a0, v35);
									v60 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									iab01d58d32b19110(cx, fp.wrapping_add(12800), v46, v52, v35);
									v64 = fla((fp as u64).wrapping_add(21504), 80);
									cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = if30dfbe5a9c6a8a1(cx, fp.wrapping_add(12800), v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 1]));
									v87 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									{ let v: R<2> = add64(v87, v86); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v82, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v82, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v96 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieebefe1fe67e5eac(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v18: R<1>;
	let mut v59: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u32;
	let mut v136: R<1>;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v169: u32;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v191: u32;
	let mut v193: u32;
	let mut v194: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v205: u32;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v212: u32;
	let mut v260: u32;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v275: R<1>;
	let mut v178: bool;
	let mut v215: R<1>;
	let mut v217: u32;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v249: R<1>;
	let mut v261: u32;
	let mut v262: R<1>;
	let mut v294: R<1>;
	let mut v180: R<1>;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v226: bool;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v286: u32;
	let mut v228: R<1>;
	let mut v230: u32;
	let mut v232: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	v18 = k;
	v59 = 0u32;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(23552), v18);
	v70 = (fp as u64).wrapping_add(40448);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i1589d6829c219f01(cx, fp.wrapping_add(23552), v18, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i31c96e1c255d59d3(cx, fp.wrapping_add(23552), v18, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v18, v114);
			v116 = bic_r(v18, v115);
			v117 = any(&v116);
			if v117 {
				'b12: {
					v120 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v121 = i3da52405010071fc(cx, fp.wrapping_add(23552), v116, v67, v120);
					v123 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v124 = i3da52405010071fc(cx, fp.wrapping_add(23552), v116, v67, v123);
					v126 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = i3da52405010071fc(cx, fp.wrapping_add(23552), v116, v67, v126);
					v129 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = v127.wrapping_add(324u64);
					v131 = (((v130 as u64)) as *const u32).read_unaligned();
					v132 = (((v130 as u64)) as *const u32).read_unaligned();
					v136 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v132 as u32), v107), splat(0u32 as u32))));
					if ((v129 == 0u32)) {
						v141 = (((v121.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v116, { let w0 = words1(v107); let w1 = words1(splat(v141 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v144 = (((v121.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
						v146 = add_r(splat(v144 as u32), mul_r(splat(4u32 as u32), v142));
						v149 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v116, v146), 1);
						v150 = bsl_r(v116, { let w0 = words1(v107); let w1 = words1(splat(v141 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						(v154, v155, v156) = (v149, v150, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v129 == 1u32)) {
							'b24: {
								v159 = (((v121.wrapping_add(544u64) as u64)) as *const u32).read_unaligned();
								v161 = clt_r(v107, splat(v159 as u32));
								v162 = and_r(v116, v161);
								v163 = bic_r(v116, v161);
								v164 = any(&v162);
								if v164 {
									v169 = (((v121.wrapping_add(548u64) as u64)) as *const u32).read_unaligned();
									v171 = add_r(splat(v169 as u32), mul_r(splat(4u32 as u32), v107));
									v174 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v162, v171), 1);
									v177 = v174;
									break 'b24;
								} else {
									v177 = splat(v59 as u32);
									break 'b24;
								}
							}
							v178 = any(&v163);
							if v178 {
								v180 = sub_r(v107, splat(v159 as u32));
								v182 = (((v121.wrapping_add(580u64) as u64)) as *const u32).read_unaligned();
								v184 = add_r(splat(v182 as u32), mul_r(splat(4u32 as u32), v180));
								v187 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v163, v184), 1);
								v188 = bsl_r(v163, v187, v177);
								(v154, v155, v156) = (v188, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								(v154, v155, v156) = (v177, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							}
						} else {
							if ((v129 == 2u32)) {
								'b34: {
									v191 = i9cb0e0f2447fc4be(cx, fp.wrapping_add(23552), v116, v121, v124);
									v193 = (((v121.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
									v194 = v193.wrapping_sub(v191);
									v196 = clt_r(v107, splat(v194 as u32));
									v197 = and_r(v116, v196);
									v198 = bic_r(v116, v196);
									v199 = any(&v197);
									if v199 {
										v215 = add_r(splat(v191 as u32), v107);
										v217 = (((v121.wrapping_add(556u64) as u64)) as *const u32).read_unaligned();
										v219 = add_r(splat(v217 as u32), mul_r(splat(4u32 as u32), v215));
										v222 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v197, v219), 1);
										v225 = v222;
										break 'b34;
									} else {
										v225 = splat(v59 as u32);
										break 'b34;
									}
								}
								v226 = any(&v198);
								if v226 {
									v228 = sub_r(v107, splat(v194 as u32));
									v230 = (((v121.wrapping_add(580u64) as u64)) as *const u32).read_unaligned();
									v232 = add_r(splat(v230 as u32), mul_r(splat(4u32 as u32), v228));
									v235 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v198, v232), 1);
									v236 = bsl_r(v198, v235, v225);
									(v154, v155, v156) = (v236, splat(0u32 as u32), splat(0u32 as u32));
									break 'b12;
								} else {
									(v154, v155, v156) = (v225, splat(0u32 as u32), splat(0u32 as u32));
									break 'b12;
								}
							} else {
								'b35: {
									v202 = (((v121.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
									v203 = bsl_r(v116, { let w0 = words1(v107); let w1 = words1(splat(v202 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v205 = (((v121.wrapping_add(564u64) as u64)) as *const u32).read_unaligned();
									v207 = add_r(splat(v205 as u32), mul_r(splat(4u32 as u32), v203));
									v210 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v116, v207), 1);
									v212 = (((v124.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v212 != 0u32)) {
										v240 = (((v81.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v241 = i3da52405010071fc(cx, fp.wrapping_add(23552), v116, v67, v240);
										v244 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v116, { let w0 = words1(v107); let w1 = words1(splat(v202 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
										v247 = ldg_u32_o((0u64.wrapping_add((v241 as u64))) as *const u8, ix_on(v116, v244), 1);
										v251 = v247;
										break 'b35;
									} else {
										v249 = bsl_r(v116, { let w0 = words1(v107); let w1 = words1(splat(v202 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v251 = v249;
										break 'b35;
									}
								}
								v255 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v251), splat(1u32 as u32))));
								v258 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v116, v255), 1);
								(v154, v155, v156) = (v210, v251, v258);
								break 'b12;
							}
						}
					}
				}
				'b23: {
					if v117 {
						if ((0u32 < v131)) {
							v260 = 0u32;
							'l29: loop {
								v261 = 4u32.wrapping_mul(v260);
								v262 = add_r(v136, splat(v261 as u32));
								{ let i = words1(v262); stj_u32(v116, splat(0u32 as u32), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v117 {
									v286 = v260.wrapping_add(1u32);
									if v117 {
										if ((v286 < v131)) {
											v260 = v286;
											continue 'l29;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				v267 = add_r(v136, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v127 as u64))) as *mut u8, v267, 1, v116, v154);
				v271 = add_r(v136, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v127 as u64))) as *mut u8, v271, 1, v116, v155);
				v275 = add_r(v136, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v127 as u64))) as *mut u8, v275, 1, v116, splat(1u32 as u32));
				if ((v131 > 4u32)) {
					v294 = add_r(v136, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v127 as u64))) as *mut u8, v294, 1, v116, v156);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `part_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieedf3b0a2caaa61f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	'b3: {
		v2 = k;
		v11 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32_o(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v16);
			v27 = i98a79a84dcf2bd9d(cx, fp.wrapping_add(10240), v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieee4c7f39641f3e9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = i3da52405010071fc(cx, fp.wrapping_add(17920), v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i3da52405010071fc(cx, fp.wrapping_add(17920), v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i3da52405010071fc(cx, fp.wrapping_add(17920), v1, a0, ((v55 as u32)));
	v58 = (fp as u64).wrapping_add(19712);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (fp as u64).wrapping_add(19720);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (fp as u64).wrapping_add(19728);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (fp as u64).wrapping_add(19736);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (fp as u64).wrapping_add(19744);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	i43b09331062bf1af(cx, fp.wrapping_add(31232), v1, v72, v49, v58.wrapping_add(40u64));
	v75 = (fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v77 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	return ;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef64436e3e6dace(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i5d4f6c3549a7980e(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i0ab8d8ba84b44132(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = ic87b024f2e471089(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i189c14e07d154371(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wv_run_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief2a06d94d1a215b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: u32;
	v1 = k;
	v11 = add64(a0, splat64(176u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = id1205011a026d2a4(cx, fp.wrapping_add(11264), v1, v12, a1);
	(v15, v16, v17) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = lda_u64(v11, v15);
				v26 = lda_u32(add64(v22, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v15);
				v29 = and_r(clt_r(splat(v16 as u32), v26), v17);
				v30 = and_r(v15, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v38 = and_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = ic3769cb257134eb6(cx, fp.wrapping_add(11264), v38, a2, a3, splat(v16 as u32));
							v47 = i2078917af0358923(cx, fp.wrapping_add(11264), v38, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v16))) as u32)));
							v49 = bsl_r(v38, eq64(v42, v47), v17);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v17;
							break 'b9;
						}
					}
					if v31 {
						v54 = v16.wrapping_add(1u32);
						(v15, v16, v17) = (v30, v54, v52);
						continue 'l1;
					} else {
						v20 = v52;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if02c3fdb2beef035(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: bool;
	let mut v13: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v21: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = (v7 == 18446744073709551615u64);
		if v8 {
			v13 = 4294967295u32;
			break 'b3;
		} else {
			v11 = (v7 as u32);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		if ((v13 == 4294967295u32)) {
			v18 = 0u32;
			break 'b6;
		} else {
			'b9: {
				if v8 {
					v23 = 4294967295u32;
					break 'b9;
				} else {
					v21 = (v7 as u32);
					v23 = v21;
					break 'b9;
				}
			}
			if ((v23 == 4294967295u32)) {
				v18 = 0u32;
				break 'b6;
			} else {
				v27 = (fp as u64).wrapping_add(14592);
				i67c6cb7ce43562bb(cx, fp.wrapping_add(17920), v0, a0, v23);
				v29 = (fp as u64).wrapping_add(26624);
				core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
				v32 = (((v27.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v18 = v32;
				break 'b6;
			}
		}
	}
	return v18;
}

/// `fx_hi`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04048f01abe6001(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: bool;
	let mut v33: bool;
	let mut v35: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32));
		v27 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v24), 1);
		v28 = (v17 == 2u32);
		if v28 {
			v30 = (v19 == 1u32);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v33 {
			v35 = (v21 != 0u32);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v33;
			break 'b6;
		}
	}
	'b9: {
		if v38 {
			v41 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1));
			v44 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v41), 1);
			v47 = v44;
			break 'b9;
		} else {
			v47 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return sub_r(v27, v47);
}

/// `ch_in_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if07b1ed360efda7f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v66: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b5: {
		v4 = k;
		v16 = (l64(a0)[first(&v4) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = (l64(a1)[first(&v4) & 7] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = add64(a0, splat64(180u64 as u64));
			v28 = lda_u32(v27, v4);
			v29 = i59dd7146e4432b86(cx, fp.wrapping_add(16896), v4, a0, v28, a4, splat(2u32 as u32));
			v30 = lda_u32(v27, v4);
			v31 = i59dd7146e4432b86(cx, fp.wrapping_add(16896), v4, a0, v30, a4, splat(3u32 as u32));
			v33 = ceq_r(a2, splat(0u32 as u32));
			v34 = and_r(v4, v33);
			v35 = lt64s(v31, splat64((0i64 as i64) as u64));
			v36 = bic_r(v4, v34);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v44 = ceq_r(a2, splat(1u32 as u32));
					v45 = and_r(v36, v44);
					v46 = any(&v45);
					if v46 {
						'b11: {
							v50 = and_r(v35, ge64s(v29, splat64((0i64 as i64) as u64)));
							v52 = and_r(v50, lt64s(v29, splat64((64i64 as i64) as u64)));
							v53 = v52;
							v54 = and_r(v45, v53);
							v55 = any(&v54);
							if v55 {
								v66 = lda_u64_o(add64(a1, cat_w(add_r(a3, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v54);
								v71 = bsl_r(v54, ne64(and_r(shrv64(v66, and_r(lo::<1, 2>(v29), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v52);
								v74 = v71;
								break 'b11;
							} else {
								v74 = v52;
								break 'b11;
							}
						}
						v75 = bsl_r(v45, v74, v35);
						v76 = orr_r(v34, v45);
						(v58, v59) = (v76, v75);
						break 'b10;
					} else {
						(v58, v59) = (v34, v35);
						break 'b10;
					}
				}
				v60 = bic_r(v36, v58);
				v61 = any(&v60);
				if v61 {
					'b16: {
						v78 = ge64s(v31, splat64((0i64 as i64) as u64));
						v79 = v78;
						v80 = and_r(v60, v79);
						v81 = any(&v80);
						if v81 {
							v87 = lda_u32_o(add64(a1, cat_w(add_r(a3, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v80);
							v91 = bsl_r(v80, eq64(v29, sx64(v87)), v78);
							v94 = v91;
							break 'b16;
						} else {
							v94 = v78;
							break 'b16;
						}
					}
					v95 = bsl_r(v60, v94, v59);
					v41 = v95;
					break 'b5;
				} else {
					v41 = v59;
					break 'b5;
				}
			} else {
				v41 = v35;
				break 'b5;
			}
		} else {
			v39 = ia22eeb3b28fc21cc(cx, fp.wrapping_add(0), v4, v16, v20, a2, a3, a4);
			v41 = v39;
			break 'b5;
		}
	}
	return v41;
}

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0a12066f0dcfb65(cx: Cx) {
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
	i6be1d1cc9f88a668(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if111658844a5f009(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(4u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = i3da52405010071fc(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v118 = i3da52405010071fc(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					ia68689ccfdca79f0(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = i3da52405010071fc(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20480), v102, v121, v125);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `po_admitted`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1352467b617c4a1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v17: i32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v144: bool;
	let mut v163: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	'b5: {
		v5 = k;
		v17 = 0i32;
		v18 = i12e53cdb82c84a59(cx, fp.wrapping_add(38400), v5, a0, a1, a2, a3);
		v19 = v18;
		v20 = and_r(v5, v19);
		v21 = bic_r(v5, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = add64(a0, splat64(208u64 as u64));
				v25 = lda_u32(v24, v21);
				v26 = ceq_r(v25, splat(4294967295u32 as u32));
				v27 = v26;
				v28 = bic_r(v21, v27);
				v29 = any(&v28);
				if v29 {
					v34 = i47004604e6b8b870(cx, fp.wrapping_add(38400), v28, a0, a1, a2);
					v36 = bsl_r(v28, ceq_r(v34, R([vdupq_n_u32(0); 1])), v26);
					v39 = v36;
					break 'b6;
				} else {
					v39 = v26;
					break 'b6;
				}
			}
			v40 = v39;
			v41 = and_r(v21, v40);
			v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v43 = orr_r(v20, v41);
			v44 = bic_r(v21, v43);
			v45 = any(&v44);
			if v45 {
				'b11: {
					v47 = i5b518efec3fc3436(cx, fp.wrapping_add(38400), v44, a0, a1, a2);
					v48 = lda_u64(a1, v44);
					v50 = lda_u32_o(add64(v48, splat64(408u64 as u64)), v44);
					v51 = cat_w(v50, R([vdupq_n_u32(0); 1]));
					v52 = lda_u64(a1, v44);
					v54 = lda_u32_o(add64(v52, splat64(412u64 as u64)), v44);
					v55 = cat_w(v54, R([vdupq_n_u32(0); 1]));
					v56 = fla((fp as u64).wrapping_add(12288), 376);
					v57 = lda_u32(v24, v44);
					v59 = lda_u64(add64(a1, splat64(24u64 as u64)), v44);
					v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v44);
					v62 = fla((fp as u64).wrapping_add(45312), 376);
					v63 = fla((fp as u64).wrapping_add(57344), 376);
					v64 = (l64(a0)[first(&v44) & 7] as u64);
					v66 = eq64(a0, splat64(v64 as u64));
					v67 = bic_r(v44, v66);
					v68 = any(&v67);
					if v68 {
						ie6bed36d1c06fbc8(cx, fp.wrapping_add(81920), v44, a0, v57);
						v72 = fla((fp as u64).wrapping_add(99840), 376);
						cpyb((fp as u64).wrapping_add(57344), (fp as u64).wrapping_add(99840), &v44, 376);
						break 'b11;
					} else {
						i94f50d20b0a459f9(cx, fp.wrapping_add(81920), v44, v64, v57);
						v76 = fla((fp as u64).wrapping_add(99840), 376);
						cpyb((fp as u64).wrapping_add(57344), (fp as u64).wrapping_add(99840), &v44, 376);
						break 'b11;
					}
				}
				cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(57344), &v44, 376);
				v80 = fla((fp as u64).wrapping_add(45616), 376);
				stj_u32(v44, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(45616)).wrapping_add(j as u64 * 376)) as *mut u8);
				v82 = fla((fp as u64).wrapping_add(45592), 376);
				stj_u64(v44, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(45592)).wrapping_add(j as u64 * 376)) as *mut u8);
				v84 = fla((fp as u64).wrapping_add(45576), 376);
				stj_u64(v44, v59, |j| (((fp as u64).wrapping_add(45576)).wrapping_add(j as u64 * 376)) as *mut u8);
				v86 = fla((fp as u64).wrapping_add(45584), 376);
				stj_u64(v44, v61, |j| (((fp as u64).wrapping_add(45584)).wrapping_add(j as u64 * 376)) as *mut u8);
				v88 = fla((fp as u64).wrapping_add(69632), 376);
				cpyb((fp as u64).wrapping_add(69632), (fp as u64).wrapping_add(45312), &v44, 376);
				v90 = fla((fp as u64).wrapping_add(24320), 376);
				cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(69632), &v44, 376);
				cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24320), &v44, 376);
				v93 = i05aaad8d29f16f2f(cx, fp.wrapping_add(38400), v44, v56);
				(v95, v96, v97, v98) = (v44, v93, v43, v42);
				'l12: loop {
					'b17: {
						v99 = any(&v95);
						if v99 {
							v107 = cne_r(v96, splat(4294967295u32 as u32));
							v108 = and_r(v95, v107);
							v109 = any(&v108);
							if v109 {
								'b22: {
									v112 = lda_u32(v24, v108);
									v113 = i59dd7146e4432b86(cx, fp.wrapping_add(38400), v108, a0, v112, v96, splat(2u32 as u32));
									v115 = ne64(v113, v47);
									v116 = and_r(v108, v115);
									v117 = bic_r(v108, v116);
									v118 = bic_r(v117, v97);
									v119 = any(&v118);
									if v119 {
										'b23: {
											v122 = lda_u32(v24, v118);
											v123 = i59dd7146e4432b86(cx, fp.wrapping_add(38400), v118, a0, v122, v96, splat(3u32 as u32));
											v124 = lda_u32(v24, v118);
											v125 = i59dd7146e4432b86(cx, fp.wrapping_add(38400), v118, a0, v124, v96, splat(4u32 as u32));
											v126 = eq64(v123, v51);
											v127 = eq64(v123, v55);
											v128 = v127;
											v129 = and_r(v118, v128);
											v130 = bic_r(v118, v128);
											v131 = any(&v129);
											if v131 {
												v139 = i6e5215117ca7cc27(cx, fp.wrapping_add(38400), v129, a0, a1, v125, a3);
												v140 = and_r(v139, splat(1));
												v143 = v140;
												break 'b23;
											} else {
												v143 = splat(v17 as u32);
												break 'b23;
											}
										}
										'b28: {
											v144 = any(&v130);
											if v144 {
												v146 = i00c7ff99569eb5b1(cx, fp.wrapping_add(38400), v130, a0, a1, a2, a3, true, v126, v125);
												v148 = bsl_r(v130, and_r(v146, splat(1)), v143);
												v151 = v148;
												break 'b28;
											} else {
												v151 = v143;
												break 'b28;
											}
										}
										v152 = cne_r(v151, R([vdupq_n_u32(0); 1]));
										v153 = i00c7ff99569eb5b1(cx, fp.wrapping_add(38400), v118, a0, a1, a2, a3, false, v126, v125);
										v155 = orr_r(v153, and_r(v127, v152));
										v158 = and_r(ceq_r(v152, R([vdupq_n_u32(0); 1])), v155);
										v159 = and_r(v118, v158);
										v160 = bsl_r(v159, splat(if false { u32::MAX } else { 0 }), v98);
										v161 = orr_r(v97, v159);
										(v134, v135) = (v161, v160);
										break 'b22;
									} else {
										(v134, v135) = (v97, v98);
										break 'b22;
									}
								}
								v136 = bic_r(v108, v134);
								v137 = any(&v136);
								if v137 {
									v163 = i05aaad8d29f16f2f(cx, fp.wrapping_add(38400), v136, v56);
									(v95, v96, v97, v98) = (v136, v163, v134, v135);
									continue 'l12;
								} else {
									(v101, v102) = (v134, v135);
									break 'b17;
								}
							} else {
								(v101, v102) = (v97, v98);
								break 'b17;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b17;
						}
					}
					v103 = bic_r(v44, v101);
					v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v102);
					v32 = v104;
					break 'b5;
				}
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v32;
}

/// `wave_semi_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1364e0bc8d30407(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = i3da52405010071fc(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `chg_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if138ca75780fbbd1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: u32;
	let mut v42: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v44: u32;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v47: u32;
	let mut v49: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: bool;
	let mut v57: bool;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v78: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v88: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v100: u32;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v113: u32;
	let mut v105: bool;
	let mut v118: u32;
	let mut v119: u32;
	let mut v127: u32;
	let mut v132: u32;
	let mut v136: u32;
	let mut v142: u32;
	let mut v149: u32;
	let mut v159: u32;
	let mut v160: u32;
	let mut v164: u32;
	let mut v172: u32;
	let mut v176: u32;
	let mut v177: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v21 = 0u32;
	v22 = (((a0 as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	(v32, v33) = (v6, v21);
	'l1: loop {
		'b4: {
			v34 = (((a1 as u64)) as *const u32).read_unaligned();
			if ((v34 == 4294967295u32)) {
				v42 = orr_r(v32, v1);
				(v37, v38) = (v42, 4294967295u32);
				break 'b4;
			} else {
				'b11: {
					v44 = (((a3 as u64)) as *const u32).read_unaligned();
					if ((v44 == 4294967295u32)) {
						'b12: {
							v47 = (((a1 as u64)) as *const u32).read_unaligned();
							v49 = 2560u32.wrapping_add(24u32.wrapping_mul(v47));
							v53 = (((v22.wrapping_add(((v49.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v54 = (v53 == 0u32);
							if v54 {
								v62 = (((v22.wrapping_add(((v49.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v63 = (v62 > 0u32);
								v66 = v63;
								break 'b12;
							} else {
								v66 = v54;
								break 'b12;
							}
						}
						if ((!v66)) {
							v69 = (((a1 as u64)) as *const u32).read_unaligned();
							v70 = 2u32.wrapping_mul(v24);
							v78 = (((v22.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v70.wrapping_add(v26.wrapping_mul(1u32)).wrapping_add(v69))) as u64))) as u64)) as *const u32).read_unaligned();
							(((a1 as u64)) as *mut u32).write_unaligned(v78);
							(v37, v38) = (v32, v33);
							break 'b4;
						} else {
							v81 = (((a1 as u64)) as *const u32).read_unaligned();
							v82 = i5c9d4f98ed8e1fe8(cx, fp.wrapping_add(3072), v1, v22, v30, v81, 0u32);
							(((a2 as u64)) as *mut u32).write_unaligned(v82.wrapping_add(48u32));
							v88 = (((v22.wrapping_add(((v82.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
							(((a3 as u64)) as *mut u32).write_unaligned(v88);
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v57 = any(&v1);
				if v57 {
					'b21: {
						v91 = (((a3 as u64)) as *const u32).read_unaligned();
						v92 = v91.wrapping_shr(8u32 as u32);
						v93 = (((a3 as u64)) as *const u32).read_unaligned();
						v94 = (v93 & 255u32);
						if ((v94 == 0u32)) {
							v98 = (((a1 as u64)) as *const u32).read_unaligned();
							v99 = v92.wrapping_add(1u32);
							v100 = i5c9d4f98ed8e1fe8(cx, fp.wrapping_add(3072), v1, v22, v30, v98, v99);
							if ((v100 != 4294967295u32)) {
								(((a2 as u64)) as *mut u32).write_unaligned(v100.wrapping_add(48u32));
								v109 = v99.wrapping_shl(8u32 as u32);
								v113 = (((v22.wrapping_add(((v100.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								(((a3 as u64)) as *mut u32).write_unaligned(((v109 | v113)));
								v104 = v6;
								break 'b21;
							} else {
								if v57 {
									v118 = (((a1 as u64)) as *const u32).read_unaligned();
									v119 = 2u32.wrapping_mul(v24);
									v127 = (((v22.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v119.wrapping_add(v26.wrapping_mul(1u32)).wrapping_add(v118))) as u64))) as u64)) as *const u32).read_unaligned();
									(((a1 as u64)) as *mut u32).write_unaligned(v127);
									(((a3 as u64)) as *mut u32).write_unaligned(4294967295u32);
									v104 = v6;
									break 'b21;
								} else {
									v104 = v1;
									break 'b21;
								}
							}
						} else {
							v104 = v1;
							break 'b21;
						}
					}
					v105 = any(&v104);
					if v105 {
						v132 = (((a2 as u64)) as *const u32).read_unaligned();
						v136 = (((v22.wrapping_add(((v132.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
						(((a2 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v136)))));
						v142 = v92.wrapping_shl(8u32 as u32);
						(((a3 as u64)) as *mut u32).write_unaligned(((v142 | v94.wrapping_sub(1u32))));
						v149 = (((v22.wrapping_add(((v132.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v149 & 255u32)) != 255u32)) {
							(v37, v38) = (v32, v33);
							break 'b4;
						} else {
							if v105 {
								v159 = (((v22.wrapping_add(((v132.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v160 = i002423e5ccfb5acb(cx, fp.wrapping_add(3072), v104, a0, v159);
								if ((v160 != 4294967295u32)) {
									v164 = 2u32.wrapping_mul(v24);
									v172 = (((v22.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v164.wrapping_add(v26.wrapping_mul(2u32)).wrapping_add(v160))) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v172 != 0u32)) {
										v176 = if any(&v104) { v160 } else { v33 };
										v177 = orr_r(v32, v104);
										(v37, v38) = (v177, v176);
										break 'b4;
									} else {
										(v37, v38) = (v32, v33);
										break 'b4;
									}
								} else {
									(v37, v38) = (v32, v33);
									break 'b4;
								}
							} else {
								(v37, v38) = (v32, v33);
								break 'b4;
							}
						}
					} else {
						(v37, v38) = (v32, v33);
						break 'b4;
					}
				} else {
					(v37, v38) = (v32, v33);
					break 'b4;
				}
			}
		}
		v39 = bic_r(v1, v37);
		v40 = any(&v39);
		if v40 {
			(v32, v33) = (v37, v38);
			continue 'l1;
		} else {
			return v38;
		}
	}
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if14a92f9cfe3d7b6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i0c8e304d92fd6b4a(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if19dc2099aa0f540(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v25 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = a6.wrapping_add(324u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a7), splat(0u32 as u32))));
		v34 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v31), 1);
		v36 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v38 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v34));
		v41 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = add_r(v41, splat(20u32 as u32));
		v45 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v42), 1);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = fla((fp as u64).wrapping_add(39168), 288);
			i852177f66d222ca2(cx, fp.wrapping_add(57856), v48, a0, a1, a4, a6, a7, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v53 = fla((fp as u64).wrapping_add(77312), 288);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(77312), &v48, 288);
			v55 = fla((fp as u64).wrapping_add(48640), 288);
			cpyb((fp as u64).wrapping_add(48640), (fp as u64).wrapping_add(39168), &v48, 288);
			v57 = fla((fp as u64).wrapping_add(9472), 288);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(48640), &v48, 288);
			v63 = i2078917af0358923(cx, fp.wrapping_add(30720), v48, v57, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v66, v67) = (v48, v63);
			break 'b3;
		} else {
			(v66, v67) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b6: {
		v68 = bic_r(v2, v66);
		v69 = any(&v68);
		if v69 {
			v71 = (((v26 as u64)) as *const u32).read_unaligned();
			v75 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v71 as u32), a7), splat(1u32 as u32))));
			v78 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v68, v75), 1);
			v79 = fla((fp as u64).wrapping_add(18944), 176);
			v80 = fla((fp as u64).wrapping_add(24576), 176);
			idd61a9fab936cbec(cx, fp.wrapping_add(30720), v68, a0, a2, v78, a3, v25);
			v82 = fla((fp as u64).wrapping_add(48640), 176);
			cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(48640), &v68, 176);
			cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(24576), &v68, 176);
			v88 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v78), splat(0u32 as u32))));
			v91 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v68, v88), 1);
			v92 = v91;
			v97 = if2206127b7128816(cx, fp.wrapping_add(30720), v68, splat64(a1 as u64), v79, v92, splat64(a6 as u64), a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v98 = bsl_w(v68, v97, v67);
			v101 = v98;
			break 'b6;
		} else {
			v101 = v67;
			break 'b6;
		}
	}
	return v101;
}

/// `ch_head_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1a3158b9d88b35e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v32: u32;
	'b4: {
		v1 = k;
		v9 = a1.wrapping_add(48u32);
		v13 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17) = (v9, 0u32);
			'l3: loop {
				v21 = (((a0.wrapping_add(((v16.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v25 = v16.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v21))));
				v26 = any(&v1);
				if v26 {
					v32 = v17.wrapping_add(1u32);
					if v26 {
						if ((v32 < v13)) {
							(v16, v17) = (v25, v32);
							continue 'l3;
						} else {
							v28 = v25;
							break 'b4;
						}
					} else {
						v28 = v25;
						break 'b4;
					}
				} else {
					v28 = v25;
					break 'b4;
				}
			}
		} else {
			v28 = v9;
			break 'b4;
		}
	}
	return v28;
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1de92a67f381584(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v12: u32;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v12 = (((v7.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return ((v12 as i64));
}

/// `wv_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2206127b7128816(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = lda_u32_o(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v25 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v26 = ia7c70f6637ff17a2(cx, fp.wrapping_add(2048), v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v35 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if245790a762804f7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v18: R<1>;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v214: bool;
	let mut v227: R<1>;
	let mut v229: u32;
	let mut v231: u32;
	let mut v233: u32;
	let mut v234: u32;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v314: bool;
	let mut v275: u32;
	let mut v279: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v356: u32;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v346: u32;
	let mut v350: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v388: u32;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v408: u64;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v426: R<2>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v433: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v447: R<2>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v453: R<1>;
	let mut v455: u32;
	let mut v459: R<1>;
	v18 = k;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (fp as u64).wrapping_add(7936);
	v73 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(28672), v18);
	v75 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	core::ptr::copy((v73 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v78 = i1589d6829c219f01(cx, fp.wrapping_add(28672), v18, a27);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v82 = i31c96e1c255d59d3(cx, fp.wrapping_add(28672), v18, v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v70) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = v97.wrapping_add(360u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = (v99 != 0u32);
			if v100 {
				v107 = v100;
				break 'b5;
			} else {
				v104 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v105 = (v104 != 0u32);
				v107 = v105;
				break 'b5;
			}
		}
		if v107 {
			return ;
		} else {
			v112 = add_r(splat(a27.wrapping_sub(v82).wrapping_mul(8u32) as u32), a28);
			v117 = (((v96.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v112, splat(v117 as u32));
			v120 = and_r(v18, v119);
			v121 = bic_r(v18, v120);
			v122 = any(&v121);
			if v122 {
				v125 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v126 = i3da52405010071fc(cx, fp.wrapping_add(28672), v121, v72, v125);
				v128 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = i3da52405010071fc(cx, fp.wrapping_add(28672), v121, v72, v128);
				v131 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = i3da52405010071fc(cx, fp.wrapping_add(28672), v121, v72, v131);
				v134 = (((v86.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v135 = i3da52405010071fc(cx, fp.wrapping_add(28672), v121, v72, v134);
				v137 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v138 = i3da52405010071fc(cx, fp.wrapping_add(28672), v121, v72, v137);
				v140 = (((v86.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v121, v72, v140);
				v142 = v138.wrapping_add(324u64);
				v143 = (((v142 as u64)) as *const u32).read_unaligned();
				v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v112), splat(3u32 as u32))));
				v150 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v121, v147), 1);
				v152 = cne_r(v150, splat(1610612737u32 as u32));
				v153 = and_r(v121, v152);
				v154 = orr_r(v120, v153);
				v155 = bic_r(v121, v154);
				v156 = any(&v155);
				if v156 {
					'b16: {
						v159 = (((v89 as u64)) as *const u32).read_unaligned();
						v161 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v162 = (((v142 as u64)) as *const u32).read_unaligned();
						v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v112), splat(0u32 as u32))));
						v169 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v155, v166), 1);
						v170 = i628f59762b6af472(cx, fp.wrapping_add(28672), v155, v126, v169, v159);
						v171 = ibffdf9f93b64413a(cx, fp.wrapping_add(28672), v155, v126, v135, v138, v112, v159);
						v172 = i6e33b4207f5dd9c7(cx, fp.wrapping_add(28672), v155, splat64(v126 as u64), v135, v138, v112, v159, v161);
						v173 = (fp as u64).wrapping_add(22784);
						v174 = v86.wrapping_add(56u64);
						v175 = (((v174 as u64)) as *const u32).read_unaligned();
						v176 = i3da52405010071fc(cx, fp.wrapping_add(28672), v155, v72, v175);
						v178 = (((v86.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v179 = i3da52405010071fc(cx, fp.wrapping_add(28672), v155, v72, v178);
						v181 = (((v86.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v182 = i3da52405010071fc(cx, fp.wrapping_add(28672), v155, v72, v181);
						v183 = (fp as u64).wrapping_add(24576);
						i6ae44a80434143d0(cx, fp.wrapping_add(28672), v155, v86, v176, v179, 5u32, v161, 2u32, v182);
						v185 = (fp as u64).wrapping_add(32256);
						core::ptr::copy((v185 as u64) as *const u8, (v183 as u64) as *mut u8, 56);
						core::ptr::copy((v183 as u64) as *const u8, (v173 as u64) as *mut u8, 56);
						v189 = (((v183.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v190 = i46135e0736da26b9(cx, fp.wrapping_add(28672), v155, v126, v170);
						v191 = v190;
						v192 = and_r(v155, v191);
						v193 = bic_r(v155, v191);
						v194 = any(&v192);
						if v194 {
							'b17: {
								v197 = ie04ce51ef8ee6f83(cx, fp.wrapping_add(28672), v192, splat64(v72 as u64), v126, v129, v132, v135, v173, v138, v141, v112, v170, v172, v159, v161);
								v198 = add_r(v170, splat(8u32 as u32));
								v201 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v192, v198), 1);
								v202 = i46135e0736da26b9(cx, fp.wrapping_add(29696), v192, v126, v170);
								v203 = v202;
								v204 = bic_r(v192, v203);
								v206 = sub_r(v201, bsl_r(v204, splat(0u32 as u32), splat(1u32 as u32)));
								v207 = i92cb75a459ad4faa(cx, fp.wrapping_add(28672), v192, v126, v135, v138, v112, v159);
								v209 = ceq_r(v207, splat(4294967295u32 as u32));
								v210 = bic_r(v192, v209);
								v211 = any(&v210);
								if v211 {
									v219 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v207), splat(2u32 as u32))));
									v222 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v210, v219), 1);
									v223 = bsl_r(v210, v222, splat(4294967295u32 as u32));
									v226 = v223;
									break 'b17;
								} else {
									v226 = splat(4294967295u32 as u32);
									break 'b17;
								}
							}
							'b24: {
								v227 = i3cdd26fc26a25905(cx, fp.wrapping_add(28672), v192, v72, v141, v197, v206, v226);
								v229 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v231 = 384u32.wrapping_add(16u32.wrapping_mul(v229));
								v233 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v234 = 8u32.wrapping_mul(v233);
								v236 = add_r(splat(v231 as u32), mul_r(splat(v234 as u32), v197));
								v238 = add_r(v236, mul_r(splat(8u32 as u32), v206));
								v240 = add64(splat64(v141 as u64), cat_w(v238, R([vdupq_n_u32(0); 1])));
								v242 = ceq_r(v227, splat(4294967295u32 as u32));
								v243 = bic_r(v192, v242);
								v244 = any(&v243);
								if v244 {
									v246 = i71f9f898b0451e24(cx, fp.wrapping_add(28672), v243, v72, v226, v227, v206);
									v247 = bsl_w(v243, v246, splat64((0i64 as i64) as u64));
									v250 = v247;
									break 'b24;
								} else {
									v250 = splat64((0i64 as i64) as u64);
									break 'b24;
								}
							}
							stg_u64_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v238, 1, v192, v250);
							v252 = mul_r(splat(4u32 as u32), v197);
							v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(1u32 as u32))));
							v258 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v192, v255), 1);
							v259 = cat_w(v258, R([vdupq_n_u32(0); 1]));
							v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(2u32 as u32))));
							v265 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v192, v262), 1);
							v271 = eq64(orr_r(v259, shl64(cat_w(v265, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), splat64((0i64 as i64) as u64));
							v272 = and_r(v192, v271);
							v273 = any(&v272);
							if v273 {
								v275 = (((v142 as u64)) as *const u32).read_unaligned();
								v279 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v275 as u32), v112), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v279, 1, v272, splat(1879048190u32 as u32));
								break 'b16;
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v214 = any(&v193);
					if v214 {
						'b27: {
							v286 = cne_r(v171, splat(4294967295u32 as u32));
							v287 = and_r(v193, v286);
							v288 = bic_r(v193, v286);
							v289 = any(&v287);
							if v289 {
								'b30: {
									v292 = ie04ce51ef8ee6f83(cx, fp.wrapping_add(28672), v287, splat64(v72 as u64), v126, v129, v132, v135, v173, v138, v141, v112, v170, v172, v159, v161);
									v293 = add_r(v170, splat(8u32 as u32));
									v296 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v287, v293), 1);
									v297 = if348bf30048c2c3d(cx, fp.wrapping_add(28672), v287, v72, v135, v141, v292, v296, v171);
									v298 = mul_r(splat(4u32 as u32), v292);
									v301 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v298, splat(1u32 as u32))));
									v304 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v287, v301), 1);
									v307 = add64(v297, sx64(v304));
									v309 = lt64s(v307, splat64((0i64 as i64) as u64));
									v310 = and_r(v287, v309);
									v311 = any(&v310);
									if v311 {
										v316 = (((v174 as u64)) as *const u32).read_unaligned();
										v317 = i3da52405010071fc(cx, fp.wrapping_add(28672), v310, v72, v316);
										{ let a = [(v317.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v310); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										(((v98 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
										v322 = orr_r(v154, v310);
										v325 = v322;
										break 'b30;
									} else {
										v325 = v154;
										break 'b30;
									}
								}
								v326 = bic_r(v287, v325);
								v327 = any(&v326);
								if v327 {
									v331 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v298, splat(2u32 as u32))));
									v333 = add64(splat64(v141 as u64), cat_w(v331, R([vdupq_n_u32(0); 1])));
									stg_u32_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v331, 1, v326, (lo::<1, 2>(v297)));
									v336 = eq64(v297, splat64((0i64 as i64) as u64));
									v337 = eq64(v307, splat64((0i64 as i64) as u64));
									v338 = and_r(v336, splat(1));
									v341 = ceq_r(v338, and_r(v337, splat(1)));
									v342 = and_r(v326, v341);
									v343 = any(&v342);
									if v343 {
										v346 = (((v142 as u64)) as *const u32).read_unaligned();
										v350 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v346 as u32), v112), splat(3u32 as u32))));
										stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v350, 1, v342, splat(1879048190u32 as u32));
										break 'b27;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v314 = any(&v288);
						if v314 {
							'b39: {
								v356 = (((v142 as u64)) as *const u32).read_unaligned();
								v360 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v356 as u32), v112), splat(2u32 as u32))));
								v363 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v288, v360), 1);
								v365 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v363.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v366 = v365;
								v367 = and_r(v288, v366);
								v368 = any(&v367);
								if v368 {
									v371 = i92cb75a459ad4faa(cx, fp.wrapping_add(28672), v367, v126, v135, v138, v112, v159);
									v373 = bsl_r(v367, cne_r(v371, splat(4294967295u32 as u32)), v365);
									v376 = v373;
									break 'b39;
								} else {
									v376 = v365;
									break 'b39;
								}
							}
							v377 = v376;
							v378 = and_r(v288, v377);
							v379 = any(&v378);
							if v379 {
								'b46: {
									v381 = i92cb75a459ad4faa(cx, fp.wrapping_add(28672), v378, v126, v135, v138, v112, v159);
									v382 = and_r(v172, splat(2147483647u32 as u32));
									v383 = ie04ce51ef8ee6f83(cx, fp.wrapping_add(28672), v378, splat64(v72 as u64), v126, v129, v132, v135, v173, v138, v141, v112, v170, v382, v159, v161);
									v384 = cne_r(v383, splat(4294967295u32 as u32));
									v386 = add_r(splat(v161.wrapping_mul(8u32) as u32), v382);
									v388 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v391 = add_r(add_r(splat(v388 as u32), mul_r(splat(128u32 as u32), v386)), splat(8u32 as u32));
									v394 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v378, v391), 1);
									v395 = cne_r(v394, splat(0u32 as u32));
									v398 = and_r(v395, splat(if ((v189 != 0u32)) { u32::MAX } else { 0 }));
									v399 = and_r(v378, v398);
									v400 = any(&v399);
									if v400 {
										'b47: {
											v403 = ie04ce51ef8ee6f83(cx, fp.wrapping_add(28672), v399, splat64(v72 as u64), v126, v129, v132, v135, v173, v138, v141, v112, v170, v172, v159, v161);
											v404 = add_r(v170, splat(8u32 as u32));
											v407 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v399, v404), 1);
											v408 = (fp as u64).wrapping_add(28672);
											core::ptr::copy((v72 as u64) as *const u8, (v408 as u64) as *mut u8, 176);
											v410 = mul_r(splat(8u32 as u32), v381);
											v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
											v415 = add64(splat64(v135 as u64), cat_w(v413, R([vdupq_n_u32(0); 1])));
											v416 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v399, v413), 1);
											v417 = i3cdd26fc26a25905(cx, fp.wrapping_add(36352), v399, v408, v141, v403, v407, v416);
											v421 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v403), splat(2u32 as u32))));
											v424 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v399, v421), 1);
											v426 = cat_w(sub_r(splat(4294967295u32 as u32), v424), R([vdupq_n_u32(0); 1]));
											v427 = ceq_r(v417, splat(4294967295u32 as u32));
											v428 = v427;
											v429 = bic_r(v399, v428);
											v430 = any(&v429);
											if v430 {
												v439 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v429, v413), 1);
												v442 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(1u32 as u32))));
												v445 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v429, v442), 1);
												v447 = i71f9f898b0451e24(cx, fp.wrapping_add(28672), v429, v72, v439, v417, sub_r(v445, splat(1u32 as u32)));
												v449 = bsl_r(v429, lt64s(v447, v426), v427);
												v452 = v449;
												break 'b47;
											} else {
												v452 = v427;
												break 'b47;
											}
										}
										v453 = bsl_r(v399, v452, splat(if false { u32::MAX } else { 0 }));
										v433 = v453;
										break 'b46;
									} else {
										v433 = splat(if false { u32::MAX } else { 0 });
										break 'b46;
									}
								}
								v435 = orr_r(v384, v433);
								v436 = and_r(v378, v435);
								v437 = any(&v436);
								if v437 {
									v455 = (((v142 as u64)) as *const u32).read_unaligned();
									v459 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v455 as u32), v112), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v459, 1, v436, splat(1879048191u32 as u32));
									return ;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2def7b78034b86c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<2>;
	let mut v239: u64;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: u64;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v142: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v236: R<1>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v192: R<2>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v15 = fla((fp as u64).wrapping_add(1280), 4);
		v239 = (fp as u64).wrapping_add(1280);
		{ let v: R<2> = a0; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v17 = fla((fp as u64).wrapping_add(1536), 4);
		{ let v = a1; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v19 = fla((fp as u64).wrapping_add(1664), 4);
		{ let v = a2; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1664)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1664)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v21 = fla((fp as u64).wrapping_add(1792), 4);
		{ let v = and_r(splat(if true { u32::MAX } else { 0 }), splat(1)); stj_u8(v4, v, |j| (((fp as u64).wrapping_add(1792)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v23 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(4608), v4, v239);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(4608), v28, v239);
				v32 = v31;
				v33 = ie2464530c675469e(cx, fp.wrapping_add(4608), v28, v239);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(4608), v28, v239);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = ie2464530c675469e(cx, fp.wrapping_add(4608), v28, v239);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v55 = ie2464530c675469e(cx, fp.wrapping_add(4608), v28, v239);
			v56 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ie2464530c675469e(cx, fp.wrapping_add(4608), v97, v239);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = ie2464530c675469e(cx, fp.wrapping_add(4608), v97, v239);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = ie2464530c675469e(cx, fp.wrapping_add(4608), v122, v239);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 2]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = ie2464530c675469e(cx, fp.wrapping_add(4608), v157, v239);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = ie2464530c675469e(cx, fp.wrapping_add(4608), v157, v239);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = ie2464530c675469e(cx, fp.wrapping_add(4608), v206, v239);
												v211 = v210;
												v212 = ie2464530c675469e(cx, fp.wrapping_add(4608), v206, v239);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8((((fp as u64).wrapping_add(1792)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 1]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						sta_u64_o(a4, v231, v128);
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `member_serves`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if30dfbe5a9c6a8a1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	'b5: {
		v3 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v3, v12);
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v14), R([vdupq_n_u32(0); 1]));
				v19 = v18;
				v20 = and_r(v14, v19);
				v21 = bic_r(v14, v19);
				v22 = lda_u64(a0, v20);
				v29 = lda_u64_o(add64(v22, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(a1)), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v20);
				v31 = and_r(ne64(v29, splat64(0u64 as u64)), splat(1));
				v32 = any(&v21);
				if v32 {
					v37 = i74375bb5b31826c5(cx, fp.wrapping_add(3584), v21, a0, a1, a2);
					v39 = bsl_r(v21, and_r(v37, splat(1)), v31);
					v42 = v39;
					break 'b6;
				} else {
					v42 = v31;
					break 'b6;
				}
			}
			v44 = bsl_r(v14, cne_r(v42, R([vdupq_n_u32(0); 1])), splat(if false { u32::MAX } else { 0 }));
			v35 = v44;
			break 'b5;
		} else {
			v35 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v35;
}

