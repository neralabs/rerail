//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `src_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2782a2a07bfb94e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v40: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v108: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v77: R<1>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = a4.wrapping_mul(16u32);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v14 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v14 as u32));
	v18 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v20 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(a3, v16), splat(v14 as u32));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, splat(v14 as u32)), a3);
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), splat(a4 as u32));
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, splat(a4 as u32)), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(a2, mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = ida2176c1484ec52b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, a0, v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v108 = bsl_r(v44, add_r(v34, splat(a4 as u32)), v34);
						(v33, v34, v35, v36, v37) = (v44, v108, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2799c5556a03fc9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v26: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v94: R<1>;
	let mut v97: u64;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v173: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v182: u16;
	let mut v183: u32;
	let mut v184: u64;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v264: R<1>;
	let mut v213: u64;
	let mut v214: u32;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: R<1>;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v259: u32;
	v2 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v26 = (cx.fp as u64 + 256);
	{ let f = [(a1 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v26 as u64) as *mut u8, 480); }
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v8, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v37 = (((v26 as u64)) as *const u32).read_unaligned();
			v39 = clt_r(v30, splat(v37 as u32));
			v40 = and_r(v29, v39);
			v41 = any(&v40);
			if v41 {
				v44 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v40, splat64(a0 as u64), splat64(v26 as u64), v30);
				v45 = v26.wrapping_add(16u64);
				v46 = cat_w(v30, R([vdupq_n_u32(0); 1]));
				v47 = mul64(v46, splat64(4u64 as u64));
				v49 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v40, v30), 4);
				v50 = add_r(v44, splat(0u32 as u32));
				{ let i = words1(v50); stj_u32(v40, v49, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v56, v57) = (v40, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v58 = any(&v56);
						if v58 {
							v69 = clt_r(v57, v49);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								v76 = add64(add64(splat64(a0 as u64), cat_w(v44, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v79 = add64(v76, cat_w(mul_r(splat(2u32 as u32), v57), R([vdupq_n_u32(0); 1])));
								v80 = v26.wrapping_add(56u64);
								v82 = add64(splat64(v80 as u64), mul64(v46, splat64(32u64 as u64)));
								v86 = lda_u32(add64(v82, mul64(cat_w(v57, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
								sta_u16(v79, v70, and_r(v86, splat(0xffff)));
								v89 = bic_r(v70, v31);
								v90 = any(&v89);
								if v90 {
									v94 = bsl_r(v89, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57) = (v89, v94);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v60 = bic_r(v40, v31);
						v61 = (cx.fp as u64 + 260);
						v62 = (((base_on(&v60, (v61 as u64)) as u64)) as *const u32).read_unaligned();
						v64 = cge_r(v30, splat(v62 as u32));
						v65 = and_r(v60, v64);
						v66 = any(&v65);
						if v66 {
							'b19: {
								v97 = v26.wrapping_add(36u64);
								v99 = ld_u32((0u64.wrapping_add((v97 as u64))) as *const u8, ix_on(v65, v30), 4);
								v102 = cne_r(and_r(v99, splat(2u32 as u32)), splat(0u32 as u32));
								v103 = and_r(v65, v102);
								v104 = bic_r(v65, v102);
								v105 = any(&v103);
								if v105 {
									v116 = (cx.fp as u64 + 476);
									v117 = (((v116 as u64)) as *const u32).read_unaligned();
									v121 = bsl_r(v103, splat(v117.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0) as u32), v32);
									v124 = v121;
									break 'b19;
								} else {
									v124 = v32;
									break 'b19;
								}
							}
							v125 = bsl_r(v104, splat(0u32 as u32), v124);
							v128 = cne_r(and_r(v99, splat(4u32 as u32)), splat(0u32 as u32));
							v129 = and_r(v65, v128);
							v130 = bic_r(v65, v128);
							v131 = (cx.fp as u64 + 476);
							v132 = (((base_on(&v129, (v131 as u64)) as u64)) as *const u32).read_unaligned();
							v134 = bsl_r(v130, splat(0u32 as u32), bsl_r(v129, splat(v132 as u32), v33));
							v135 = (((v131 as u64)) as *const u32).read_unaligned();
							v137 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v65, a2, 1u32, splat(4u32.wrapping_mul(v135) as u32), splat(8u32 as u32));
							v139 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v65, a2, 1u32, mul_r(splat(8u32 as u32), v125), 8u32);
							v140 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v65, a2, 1u32, v134, 8u32);
							v141 = ceq_r(v137, splat(4294967295u32 as u32));
							v143 = orr_r(v141, ceq_r(v139, splat(4294967295u32 as u32)));
							v146 = orr_r(v143, ceq_r(v140, splat(4294967295u32 as u32)));
							v147 = and_r(v65, v146);
							v148 = orr_r(v31, v147);
							v149 = bic_r(v65, v148);
							v150 = any(&v149);
							if v150 {
								v152 = add_r(v44, splat(4u32 as u32));
								{ let i = words1(v152); stj_u32(v149, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v156 = add_r(v44, splat(40u32 as u32));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v149, a0, v156, v137, splat(v157 as u32), 4u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v149, a0, add_r(v44, splat(56u32 as u32)), v139, v125, 8u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v149, a0, add_r(v44, splat(72u32 as u32)), v140, v134, 1u32);
								(v108, v109, v110, v111) = (v149, v148, v125, v134);
								break 'b18;
							} else {
								(v108, v109, v110, v111) = (v8, v148, v125, v134);
								break 'b18;
							}
						} else {
							(v108, v109, v110, v111) = (v8, v31, v32, v33);
							break 'b18;
						}
					}
					'b26: {
						v112 = bic_r(v60, v108);
						v113 = bic_r(v112, v109);
						v114 = any(&v113);
						if v114 {
							'b27: {
								v165 = ceq_r(v49, splat(1u32 as u32));
								v166 = v165;
								v167 = and_r(v113, v166);
								v168 = (cx.fp as u64 + 472);
								v169 = (((base_on(&v167, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v173 = (((base_on(&v167, (a0.wrapping_add(((v169.wrapping_add(32u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v175 = and_r(v165, splat(if ((v173 == 1u32)) { u32::MAX } else { 0 }));
								v176 = v175;
								v177 = and_r(v113, v176);
								v178 = (((base_on(&v177, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v182 = (((base_on(&v177, (a0.wrapping_add(((v178 as u64))).wrapping_add(16u64) as u64)) as u64)) as *const u16).read_unaligned();
								v183 = (v182 as u32);
								v184 = v26.wrapping_add(56u64);
								v188 = ld_u32(base_on(&v177, 0u64.wrapping_add((v184 as u64)).wrapping_add(0u64)), ix_on(v177, v30), 32);
								v191 = and_r(v175, ceq_r(splat(v183 as u32), v188));
								v192 = and_r(v113, v191);
								v193 = any(&v192);
								if v193 {
									v201 = add_r(v44, splat(4u32 as u32));
									{ let i = words1(v201); stj_u32(v192, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v205 = orr_r(v108, v192);
									v208 = v205;
									break 'b27;
								} else {
									v208 = v108;
									break 'b27;
								}
							}
							v209 = bic_r(v113, v208);
							v210 = bic_r(v209, v109);
							v211 = any(&v210);
							if v211 {
								'b34: {
									v213 = (cx.fp as u64 + 484);
									v214 = (((v213 as u64)) as *const u32).read_unaligned();
									v217 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v210, a2, 1u32, splat(4u32.wrapping_mul(v214.wrapping_add(1u32)) as u32), splat(8u32 as u32));
									v218 = (cx.fp as u64 + 476);
									v219 = (((v218 as u64)) as *const u32).read_unaligned();
									if ((v219 > 1u32)) {
										v223 = (((v218 as u64)) as *const u32).read_unaligned();
										v224 = bsl_r(v210, splat(v223 as u32), v34);
										v228 = v224;
										break 'b34;
									} else {
										v226 = bsl_r(v210, splat(1u32 as u32), v34);
										v228 = v226;
										break 'b34;
									}
								}
								v230 = i1a82c9fa95a80a29(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), v228), 8u32);
								v231 = ceq_r(v217, splat(4294967295u32 as u32));
								v234 = orr_r(v231, ceq_r(v230, splat(4294967295u32 as u32)));
								v235 = and_r(v210, v234);
								v236 = orr_r(v109, v235);
								v237 = bic_r(v210, v208);
								v238 = bic_r(v237, v236);
								v239 = any(&v238);
								if v239 {
									v241 = add_r(v44, splat(24u32 as u32));
									v243 = add64(splat64(a0 as u64), cat_w(v241, R([vdupq_n_u32(0); 1])));
									v244 = (((v213 as u64)) as *const u32).read_unaligned();
									{ let i = words1(v241); stj_u64(v238, splat64(((v244.wrapping_sub(1u32) as u64)) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v248 = add_r(v44, splat(32u32 as u32));
									v249 = (((v213 as u64)) as *const u32).read_unaligned();
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v238, a0, v248, v217, splat(v249.wrapping_add(1u32) as u32), 4u32);
									v252 = add_r(v44, splat(40u32 as u32));
									v253 = (((v218 as u64)) as *const u32).read_unaligned();
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v238, a0, v252, v230, splat(v253 as u32), 4u32);
									v255 = add_r(v44, splat(48u32 as u32));
									v256 = (((v218 as u64)) as *const u32).read_unaligned();
									v258 = add_r(v230, splat(4u32.wrapping_mul(v256) as u32));
									v259 = (((v218 as u64)) as *const u32).read_unaligned();
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v238, a0, v255, v258, splat(v259 as u32), 4u32);
									(v196, v197) = (v236, v228);
									break 'b26;
								} else {
									(v196, v197) = (v236, v228);
									break 'b26;
								}
							} else {
								(v196, v197) = (v109, v34);
								break 'b26;
							}
						} else {
							(v196, v197) = (v109, v34);
							break 'b26;
						}
					}
					v198 = bic_r(v40, v196);
					v199 = any(&v198);
					if v199 {
						v264 = bsl_r(v198, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31, v32, v33, v34) = (v198, v264, v196, v110, v111, v197);
						continue 'l1;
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
	}
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2ca3e78933e2eb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: i64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v58: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v80: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v97: R<2>;
	let mut v104: bool;
	let mut v98: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v156: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v159: R<2>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v134: R<2>;
	let mut v166: bool;
	let mut v160: bool;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v255: R<1>;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v210: R<2>;
	let mut v198: R<2>;
	let mut v216: bool;
	let mut v211: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v242: R<2>;
	'b5: {
		v4 = k;
		v14 = 0i64;
		v16 = (l64(a0)[first(&v4)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = (l64(a4)[first(&v4)] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = fla(cx.fp as u64 + 1280, 24);
			{ let i = words1(iota(0)); stj_u64(v4, a0, |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v29 = fla(cx.fp as u64 + 1288, 24);
			{ let i = words1(iota(0)); stj_u32(v4, a1, |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v31 = fla(cx.fp as u64 + 1292, 24);
			{ let i = words1(iota(0)); stj_u32(v4, a2, |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v33 = fla(cx.fp as u64 + 1296, 24);
			{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v35 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v27);
			v38 = cne_r(v35, splat(1u32 as u32));
			v39 = and_r(v4, v38);
			v40 = bic_r(v4, v39);
			v41 = any(&v40);
			if v41 {
				'b9: {
					v47 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, v27);
					v48 = v47;
					v49 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, v27);
					if v41 {
						v52 = 0u32;
						'l8: loop {
							v53 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, v27);
							if v41 {
								v58 = v52.wrapping_add(1u32);
								if v41 {
									if ((v58 < 256u32)) {
										v52 = v58;
										continue 'l8;
									} else {
										break 'b9;
									}
								} else {
									break 'b9;
								}
							} else {
								break 'b9;
							}
						}
					} else {
						break 'b9;
					}
				}
				'b17: {
					if v41 {
						v66 = 0u32;
						'l16: loop {
							v67 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, v27);
							if v41 {
								v80 = v66.wrapping_add(1u32);
								if v41 {
									if ((v80 < 256u32)) {
										v66 = v80;
										continue 'l16;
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
					} else {
						break 'b17;
					}
				}
				v69 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, v27);
				v70 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v72 = ceq_r(v70, R([vdupq_n_u32(0); 1]));
				v73 = and_r(v40, v72);
				v74 = orr_r(v39, v73);
				v75 = bic_r(v40, v74);
				v76 = any(&v75);
				if v76 {
					'b31: {
						v89 = ceq_r(v48, splat(0u32 as u32));
						v90 = and_r(v75, v89);
						v91 = bic_r(v75, v89);
						v92 = any(&v90);
						if v92 {
							(v100, v101, v102, v103) = (v90, splat64(0u64 as u64), splat64(v14 as u64), splat64(0u64 as u64));
							'l30: loop {
								v104 = any(&v100);
								if v104 {
									v106 = lt64(v101, v69);
									v107 = v106;
									v108 = and_r(v100, v107);
									v109 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
									v111 = and_r(v106, v109);
									v112 = and_r(v100, v111);
									v113 = any(&v112);
									if v113 {
										v116 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v112, v27);
										v118 = shr64(v116, (1u64 as u32) % 64);
										v123 = bsl_w(v112, eor_r(v118, sub64(R([vdupq_n_u32(0); 2]), and_r(v116, splat64(1u64 as u64)))), v102);
										v124 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v112, v27);
										v126 = eq64(v123, a3);
										v127 = and_r(v112, v126);
										v128 = bsl_w(v127, v124, v103);
										v129 = bic_r(v112, v74);
										v130 = any(&v129);
										if v130 {
											v134 = bsl_w(v129, add64(v101, splat64(1u64 as u64)), v101);
											(v100, v101, v102, v103) = (v129, v134, v123, v128);
											continue 'l30;
										} else {
											v97 = v128;
											break 'b31;
										}
									} else {
										v97 = v103;
										break 'b31;
									}
								} else {
									v97 = v103;
									break 'b31;
								}
							}
						} else {
							v97 = splat64(0u64 as u64);
							break 'b31;
						}
					}
					'b40: {
						v98 = any(&v91);
						if v98 {
							'b44: {
								v138 = ceq_r(v48, splat(1u32 as u32));
								v139 = and_r(v91, v138);
								v140 = bic_r(v91, v138);
								v141 = any(&v139);
								if v141 {
									v149 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v139, v27);
									v151 = shr64(v149, (1u64 as u32) % 64);
									v156 = eor_r(v151, sub64(R([vdupq_n_u32(0); 2]), and_r(v149, splat64(1u64 as u64))));
									(v162, v163, v164, v165) = (v139, splat64(0u64 as u64), splat64((0i64 as i64) as u64), v97);
									'l43: loop {
										v166 = any(&v162);
										if v166 {
											v168 = lt64(v163, v69);
											v169 = v168;
											v170 = and_r(v162, v169);
											v171 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v173 = and_r(v168, v171);
											v174 = and_r(v162, v173);
											v175 = any(&v174);
											if v175 {
												v178 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v174, v27);
												v182 = bsl_w(v174, add64(v164, v178), v164);
												v183 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v174, v27);
												v185 = v156;
												v190 = eq64(add64(v185, v182), a3);
												v191 = and_r(v174, v190);
												v192 = bsl_w(v191, v183, v165);
												v193 = bic_r(v174, v74);
												v194 = any(&v193);
												if v194 {
													v198 = bsl_w(v193, add64(v163, splat64(1u64 as u64)), v163);
													(v162, v163, v164, v165) = (v193, v198, v182, v192);
													continue 'l43;
												} else {
													v159 = v192;
													break 'b44;
												}
											} else {
												v159 = v165;
												break 'b44;
											}
										} else {
											v159 = v165;
											break 'b44;
										}
									}
								} else {
									v159 = v97;
									break 'b44;
								}
							}
							v160 = any(&v140);
							if v160 {
								'b60: {
									v202 = ceq_r(v48, splat(2u32 as u32));
									v203 = and_r(v140, v202);
									v204 = bic_r(v140, v202);
									v205 = any(&v203);
									if v205 {
										(v213, v214, v215) = (v203, splat64(0u64 as u64), v159);
										'l59: loop {
											v216 = any(&v213);
											if v216 {
												v218 = lt64(v214, v69);
												v219 = v218;
												v220 = and_r(v213, v219);
												v221 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v223 = and_r(v218, v221);
												v224 = and_r(v213, v223);
												v225 = any(&v224);
												if v225 {
													v228 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v224, v27);
													v229 = v228;
													v230 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v224, v27);
													v234 = eq64(v229, a3);
													v235 = and_r(v224, v234);
													v236 = bsl_w(v235, v230, v215);
													v237 = bic_r(v224, v74);
													v238 = any(&v237);
													if v238 {
														v242 = bsl_w(v237, add64(v214, splat64(1u64 as u64)), v214);
														(v213, v214, v215) = (v237, v242, v236);
														continue 'l59;
													} else {
														v210 = v236;
														break 'b60;
													}
												} else {
													v210 = v215;
													break 'b60;
												}
											} else {
												v210 = v215;
												break 'b60;
											}
										}
									} else {
										v210 = v159;
										break 'b60;
									}
								}
								v211 = orr_r(v74, v204);
								(v144, v145) = (v211, v210);
								break 'b40;
							} else {
								(v144, v145) = (v74, v159);
								break 'b40;
							}
						} else {
							(v144, v145) = (v74, v97);
							break 'b40;
						}
					}
					v146 = bic_r(v75, v144);
					v147 = any(&v146);
					if v147 {
						v245 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
						v247 = ceq_r(v245, R([vdupq_n_u32(0); 1]));
						v248 = and_r(v146, v247);
						v249 = orr_r(v144, v248);
						v250 = bic_r(v146, v249);
						v251 = any(&v250);
						if v251 {
							sta_u64(a4, v250, v145);
							v255 = bsl_r(v250, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
							v45 = v255;
							break 'b5;
						} else {
							v45 = splat(if false { u32::MAX } else { 0 });
							break 'b5;
						}
					} else {
						v45 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v45 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v43 = i44cd9bf177299dfe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, a1, a2, a3, v20);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2e0bbb0de0c06aa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<1>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<1>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 37376);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words1(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_match_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia30241e973135ae0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v77: R<1>;
	let mut v83: bool;
	let mut v78: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = (l64(a1)[first(&v1)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v1)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i58d31e9e0904b04e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3, a4, a5);
			v33 = lo::<1, 2>(v32);
			v35 = lo::<1, 2>(shr64(v32, (32u64 as u32) % 64));
			v37 = ceq_r(v35, splat(1u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v47 = ceq_r(v35, splat(3u32 as u32));
					v48 = and_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v54 = lda_u32(add64(add64(a1, splat64(32u64 as u64)), splat64(4u64 as u64)), v48);
						v55 = bsl_r(v48, v54, splat(1u32 as u32));
						v56 = orr_r(v38, v48);
						(v59, v60) = (v56, v55);
						break 'b8;
					} else {
						(v59, v60) = (v38, splat(1u32 as u32));
						break 'b8;
					}
				}
				v61 = bic_r(v39, v59);
				v62 = any(&v61);
				if v62 {
					'b14: {
						v65 = ceq_r(v35, splat(2u32 as u32));
						v66 = and_r(v61, v65);
						v67 = any(&v66);
						if v67 {
							v70 = add64(a1, splat64(8u64 as u64));
							v71 = lda_u64(v70, v66);
							v72 = add64(a1, splat64(32u64 as u64));
							v73 = lda_u64(v70, v66);
							v74 = if3649891c73247cb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v66, v71, v72, v73, v33);
							(v80, v81, v82) = (v66, v74, splat(0u32 as u32));
							'l13: loop {
								v83 = any(&v80);
								if v83 {
									v86 = cne_r(v81, splat(4294967295u32 as u32));
									v87 = and_r(v80, v86);
									v88 = any(&v87);
									if v88 {
										v92 = bsl_r(v87, add_r(v82, splat(1u32 as u32)), v82);
										v93 = bic_r(v87, v59);
										v94 = any(&v93);
										if v94 {
											v97 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a1, v33, v81);
											v98 = bsl_r(v93, v97, v81);
											(v80, v81, v82) = (v93, v98, v92);
											continue 'l13;
										} else {
											v77 = v92;
											break 'b14;
										}
									} else {
										v77 = v82;
										break 'b14;
									}
								} else {
									v77 = v82;
									break 'b14;
								}
							}
						} else {
							v77 = splat(0u32 as u32);
							break 'b14;
						}
					}
					v78 = bsl_r(v61, v77, v60);
					v44 = v78;
					break 'b5;
				} else {
					v44 = v60;
					break 'b5;
				}
			} else {
				v44 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v42 = ied3a85e45b29052b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, v25, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `order_seal_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia30761fdbb4f36ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	i775841d21b379631(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
	cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `own_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia30808b8d9a55259(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = v15;
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v16);
			v20 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v22 = lda_u32(add64(v20, splat64(4u64 as u64)), v17);
			v23 = any(&v18);
			if v23 {
				v29 = lda_u64(a0, v18);
				v31 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
				v36 = lda_u32(add64(v29, cat_w(add_r(add_r(v31, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
				v37 = bsl_r(v18, v36, v22);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia33283cf07538227(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v18)) as u32), a4), 1u32);
		v23 = lo::<1, 2>(v22);
		v25 = cne_r(v23, splat(255u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i0ace24770fe25b37(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, a6, a7);
			v30 = bsl_r(v26, v29, v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	return v33;
}

/// `same_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia34acfa3e3d044f8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v59: R<1>;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v14 = (l64(a0)[first(&v3)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27, v28) = (v3, splat(0u32 as u32), splat(if v13 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(v26, a2);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							v46 = and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v26), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32));
							v47 = i78280d0032353430(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v38, a0, a3, v46);
							v48 = i78280d0032353430(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v38, a0, a4, v46);
							v50 = ne64(v47, v48);
							v51 = and_r(v38, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v27);
							v53 = orr_r(v28, v51);
							v54 = bic_r(v38, v53);
							v55 = any(&v54);
							if v55 {
								v59 = bsl_r(v54, add_r(v26, splat(1u32 as u32)), v26);
								(v25, v26, v27, v28) = (v54, v59, v52, v53);
								continue 'l3;
							} else {
								(v31, v32) = (v53, v52);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v3, v31);
				v34 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v21 = i1e1a1e14e1dfb401(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, a3, a4);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia35dc76e52bd28ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u64, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v31: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	'b3: {
		v1 = k;
		v9 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a2.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v19.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v23 == 0u32)) {
			v31 = splat(0u32 as u32);
			break 'b3;
		} else {
			v27 = v23.wrapping_sub(1u32);
			v28 = i47c9d3c7d89426cb(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a3, a4, a5);
			v29 = and_r(v28, splat(v27 as u32));
			(v33, v34, v35, v36, v37) = (v1, splat(0u32 as u32), v29, splat(v9 as u32), v11);
			'l4: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(v34, splat(v27 as u32));
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35));
								v55 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v52), 1);
								v57 = ceq_r(v55, splat(0u32 as u32));
								v58 = and_r(v47, v57);
								v59 = bsl_r(v58, splat(0u32 as u32), v36);
								v60 = orr_r(v37, v58);
								v61 = bic_r(v47, v60);
								v62 = any(&v61);
								if v62 {
									'b15: {
										v67 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v55.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v68 = v67;
										v69 = and_r(v61, v68);
										v70 = any(&v69);
										if v70 {
											v79 = ie8dc7225cf5858ea(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v69, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a3, v55, splat64(a4 as u64), a5);
											v80 = bsl_r(v69, v79, v67);
											v83 = v80;
											break 'b15;
										} else {
											v83 = v67;
											break 'b15;
										}
									}
									v84 = v83;
									v85 = and_r(v61, v84);
									v86 = bsl_r(v85, v55, v59);
									v87 = orr_r(v60, v85);
									v88 = bic_r(v61, v87);
									v91 = bsl_r(v88, and_r(add_r(v35, splat(1u32 as u32)), splat(v27 as u32)), v35);
									(v73, v74, v75) = (v87, v91, v86);
									break 'b14;
								} else {
									(v73, v74, v75) = (v60, v35, v59);
									break 'b14;
								}
							}
							v76 = bic_r(v47, v73);
							v77 = any(&v76);
							if v77 {
								v94 = bsl_r(v76, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36, v37) = (v76, v94, v74, v75, v73);
								continue 'l4;
							} else {
								(v40, v41) = (v73, v75);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v1, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36e4de849336240(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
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
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: u64;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: u64;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	v9 = k;
	v48 = (l64(a3)[first(&v9)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v9, v50);
	v52 = any(&v51);
	if v52 {
		v54 = (cx.fp as u64 + 7936);
		v55 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v57 = (cx.fp as u64 + 55808);
		{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v55 as u64) as *mut u8, 176); }
		{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v54 as u64) as *mut u8, 176); }
		v60 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
		v62 = ceq_r(v60, splat(4294967295u32 as u32));
		v63 = and_r(v9, v62);
		v64 = bic_r(v9, v63);
		v65 = any(&v64);
		if v65 {
			'b7: {
				v69 = (words1(v60)[first(&v64)] as u32);
				v70 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v64, a5, a3, v69);
				v72 = lda_u32(add64(a3, splat64(12u64 as u64)), v64);
				v77 = bsl_w(v64, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v60, v72), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v79 = lda_u32(add64(a3, splat64(16u64 as u64)), v64);
				v83 = bsl_w(v64, add64(splat64(a2 as u64), cat_w(mul_r(v60, v79), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v89 = mul64(cat_w(mul_r(v60, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v91 = bsl_w(v64, add64(splat64(a4 as u64), v89), splat64(a4 as u64));
				v93 = bsl_w(v64, add64(splat64(a5 as u64), v89), splat64(a5 as u64));
				v96 = add_r(mul_r(sub_r(splat(a27 as u32), v70), splat(8u32 as u32)), a28);
				v97 = lda_u32(a3, v64);
				v102 = lda_u32(add64(v91, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v64);
				v103 = cge_r(v96, v102);
				v104 = v103;
				v105 = bic_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v110 = lda_u32(add64(v93, splat64(360u64 as u64)), v105);
					v111 = cne_r(v110, splat(0u32 as u32));
					v112 = v111;
					v113 = bic_r(v105, v112);
					v115 = lda_u32(add64(v93, splat64(364u64 as u64)), v113);
					v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
					v121 = v118;
					break 'b7;
				} else {
					v121 = v103;
					break 'b7;
				}
			}
			v122 = v121;
			v123 = and_r(v64, v122);
			v124 = orr_r(v63, v123);
			v125 = bic_r(v64, v124);
			v126 = any(&v125);
			if v126 {
				'b12: {
					v128 = fla(cx.fp as u64 + 19968, 216);
					v129 = fla(cx.fp as u64 + 26880, 216);
					v130 = (l64(v77)[first(&v125)] as u64);
					v131 = (l64(v83)[first(&v125)] as u64);
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v54, v130, v131, true);
					v133 = fla(cx.fp as u64 + 58880, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v125, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v125, 216);
					v136 = fla(cx.fp as u64 + 33792, 64);
					v137 = add64(v77, splat64(4u64 as u64));
					v138 = lda_u32(v137, v125);
					v139 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v54, v138);
					v140 = fla(cx.fp as u64 + 20180, 216);
					v141 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v142 = fla(cx.fp as u64 + 35840, 64);
					v143 = (l64(v139)[first(&v125)] as u64);
					v145 = eq64(v139, splat64(v143 as u64));
					v146 = bic_r(v125, v145);
					v147 = any(&v146);
					if v147 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v139, v141);
						v151 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v125, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v143, v141);
						v155 = fla(cx.fp as u64 + 41984, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v125, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v125, 64);
					v159 = lda_u32(v137, v125);
					v160 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v54, v159);
					v161 = fla(cx.fp as u64 + 20144, 216);
					v162 = ld_u64(((cx.fp as u64 + 20144)) as *const u8, iota(0), 216);
					v164 = lda_u32(add64(v162, splat64(340u64 as u64)), v125);
					v167 = bsl_r(v125, cne_r(v164, splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
					v168 = and_r(v125, v167);
					v169 = any(&v168);
					if v169 {
						v171 = fla(cx.fp as u64 + 38912, 64);
						cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v168, 64);
						v173 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
						{ let a = l64(add64(v173, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v168); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v178 = fla(cx.fp as u64 + 38912, 64);
					cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v125, 64);
					v180 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
					v182 = lda_u32(add64(v180, splat64(8u64 as u64)), v125);
					v185 = ceq_r(cne_r(v182, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
					v186 = and_r(v125, v185);
					v187 = any(&v186);
					if v187 {
						v189 = (l64(v160)[first(&v186)] as u64);
						i4e43d0c6c95e244e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v186, v128, v189);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v194 = lda_u32(add64(v77, splat64(8u64 as u64)), v125);
					v195 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v54, v194);
					v196 = (l64(v160)[first(&v125)] as u64);
					v197 = (l64(v195)[first(&v125)] as u64);
					idd3f8919454098ab(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v125, v128, v136, v196, v197);
					cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v125, 64);
					v200 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
					v202 = lda_u32(add64(v200, splat64(8u64 as u64)), v125);
					v205 = ceq_r(cne_r(v202, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
					v206 = and_r(v125, v205);
					v207 = any(&v206);
					if v207 {
						v209 = add64(v93, splat64(372u64 as u64));
						v211 = lda_u64(add64(v160, splat64(320u64 as u64)), v206);
						sta_u32(v209, v206, (lo::<1, 2>(v211)));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				cpy(at((cx.fp as u64 + 38912), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v125, 64);
				v217 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 64);
				v219 = lda_u32(add64(v217, splat64(8u64 as u64)), v125);
				v221 = cne_r(v219, splat(0u32 as u32));
				v222 = and_r(v125, v221);
				v223 = any(&v222);
				if v223 {
					v225 = add64(v93, splat64(360u64 as u64));
					v226 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v228 = lda_u32(add64(v226, splat64(8u64 as u64)), v222);
					sta_u32(v225, v222, orr_r(splat(2147483648u32 as u32), v228));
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
		i6bddfe2b46e20b27(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v9, a0, a1, a2, v48, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36f1278cfec13c9(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v54: R<1>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = (((a1 as u64)) as *const u32).read_unaligned();
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = fla(cx.fp as u64 + 5888, 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v12 = fla(cx.fp as u64 + 5892, 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v9 as u32), |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = i20b5e8af0f922145(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v7);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 5900, 24);
	v18 = i20b5e8af0f922145(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v9);
	{ let i = words1(iota(0)); stj_u32(v0, v18, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	(v21, v22, v23) = (v0, splat(v9 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v29 = cne_r(v22, splat(4294967295u32 as u32));
				v32 = and_r(v29, cne_r(v22, splat(v7 as u32)));
				v33 = and_r(v21, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla(cx.fp as u64 + 7168, 80);
					v38 = fla(cx.fp as u64 + 9728, 80);
					i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
					v40 = fla(cx.fp as u64 + 22016, 80);
					cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v33, 80);
					cpy(at((cx.fp as u64 + 7168), iota(0), 80), at((cx.fp as u64 + 9728), iota(0), 80), &v33, 80);
					v43 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v37);
					v45 = bsl_r(v33, add_r(v23, v43), v23);
					v46 = fla(cx.fp as u64 + 7220, 80);
					v47 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v47, v22);
					(v21, v22, v23) = (v33, v48, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v26 = fla(cx.fp as u64 + 5908, 24);
			v27 = (v7 == 4294967295u32);
			if v27 {
				v54 = splat(if v27 { u32::MAX } else { 0 });
				break 'b9;
			} else {
				v52 = cne_r(v22, splat(v7 as u32));
				v54 = v52;
				break 'b9;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u8(v0, and_r(v54, splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla(cx.fp as u64 + 5904, 24);
			v57 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = bic_r(v0, v58);
			v61 = any(&v59);
			if v61 {
				v63 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v64 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v66 = cgt_r(v63, v64);
				v67 = and_r(v59, v66);
				v68 = bic_r(v59, v66);
				v69 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v70 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v71 = bsl_r(v68, v70, v69);
				v74 = v71;
				break 'b12;
			} else {
				v74 = splat(v4 as u32);
				break 'b12;
			}
		}
		v75 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v76 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v60, add_r(sub_r(v75, v76), v23), v74), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v81 = fla(cx.fp as u64 + 12288, 24);
		cpy(at((cx.fp as u64 + 12288), iota(0), 24), at((cx.fp as u64 + 5888), iota(0), 24), &v0, 24);
		return ;
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3a61c4f80751619(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3dea5640f89ee58(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u32;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
					v122 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v123 = 320u32.wrapping_add(v122);
					v125 = (((v120.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v127 = v123.wrapping_sub(v125).checked_div(4u32).unwrap_or(0);
					v130 = v127;
					break 'b13;
				} else {
					v130 = 0u32;
					break 'b13;
				}
			}
			v132 = clt_r(v80, splat(v130 as u32));
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
				v142 = (((v140.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(v142 as u32), mul_r(splat(4u32 as u32), v80));
				{ let i = words1(v144); stj_u32(v133, splat(0u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia412b25753b2d589(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55808);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, true);
				v110 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
			v135 = (((v114 as u64)) as *const u32).read_unaligned();
			v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v135);
			v137 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
			v138 = fla(cx.fp as u64 + 33808, 64);
			v139 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
			v140 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
			v141 = i4ecc442971cccbe0(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v140, v76);
			sta_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v141)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `ch_projects`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia42fbeb918715b69(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	let mut v24: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v39: u32;
	let mut v43: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v58: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v67: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: bool;
	let mut v75: R<1>;
	let mut v87: R<1>;
	let mut v92: u32;
	let mut v93: bool;
	let mut v79: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v212: u32;
	let mut v116: bool;
	let mut v105: bool;
	let mut v106: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v118: u32;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v203: u32;
	let mut v142: bool;
	let mut v138: bool;
	let mut v145: bool;
	let mut v148: bool;
	let mut v139: R<1>;
	let mut v198: bool;
	let mut v199: R<1>;
	let mut v126: R<1>;
	let mut v127: u32;
	let mut v128: bool;
	let mut v132: u32;
	let mut v135: u32;
	let mut v136: bool;
	let mut v155: u32;
	let mut v159: u32;
	let mut v161: bool;
	let mut v164: bool;
	let mut v169: u32;
	let mut v173: u32;
	let mut v175: bool;
	let mut v178: bool;
	let mut v179: bool;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: u32;
	let mut v187: bool;
	let mut v191: bool;
	let mut v194: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v19 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = a1.wrapping_add(48u32);
		v21 = (0u32 < v19);
		if v21 {
			(v23, v24) = (v20, 0u32);
			'l3: loop {
				v28 = (((a0.wrapping_add(((v23.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v23.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v28))));
				v33 = any(&v3);
				if v33 {
					v43 = v24.wrapping_add(1u32);
					if v33 {
						if ((v43 < v19)) {
							(v23, v24) = (v32, v43);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = v20;
			break 'b4;
		}
	}
	'b12: {
		v39 = (((a0.wrapping_add(((v35.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v21 {
			(v51, v52, v53, v54, v55) = (v3, v20, v15, v10, 0u32);
			'l11: loop {
				'b19: {
					v58 = (((base_on(&v51, (a0.wrapping_add(((v52 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v62 = (((base_on(&v51, (a0.wrapping_add(((v52.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v63 = any(&v51);
					if v63 {
						if ((0u32 < v62)) {
							(v72, v73, v74, v75) = (v51, 0u32, v53, v54);
							'l20: loop {
								'b37: {
									'b29: {
										v79 = v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v73))));
										v81 = a0.wrapping_add(((v79 as u64)));
										v82 = (((base_on(&v72, (v81 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v82 == 6u32)) {
											'b32: {
												if ((v58 == 1u32)) {
													break 'b32;
												} else {
													if ((v58 == 2u32)) {
														break 'b32;
													} else {
														break 'b29;
													}
												}
											}
											v105 = if any(&v72) { true } else { v74 };
											v106 = orr_r(v75, v72);
											(v100, v101) = (v106, v105);
											break 'b37;
										} else {
											break 'b29;
										}
									}
									v116 = any(&v72);
									if v116 {
										v118 = (((v81 as u64)) as *const u32).read_unaligned();
										if ((v118 != 1u32)) {
											(v100, v101) = (v75, v74);
											break 'b37;
										} else {
											if v116 {
												'b52: {
													if v116 {
														'b53: {
															v142 = (0u32 < v39);
															if v142 {
																v145 = if any(&v72) { true } else { v142 };
																v148 = v145;
																break 'b53;
															} else {
																v148 = v142;
																break 'b53;
															}
														}
														if v148 {
															(v126, v127, v128) = (v72, 0u32, false);
															'l58: loop {
																'b61: {
																	v132 = v35.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v127))));
																	v135 = (((base_on(&v126, (a0.wrapping_add(((v132 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v136 = (v135 == 2u32);
																	if v136 {
																		v155 = (((base_on(&v126, (a0.wrapping_add(((v132.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v159 = (((base_on(&v126, (a0.wrapping_add(((v79.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v161 = if any(&v126) { ((v155 == v159)) } else { v136 };
																		v164 = v161;
																		break 'b61;
																	} else {
																		v164 = v136;
																		break 'b61;
																	}
																}
																'b64: {
																	if v164 {
																		v169 = (((base_on(&v126, (a0.wrapping_add(((v132.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v173 = (((base_on(&v126, (a0.wrapping_add(((v79.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v175 = if any(&v126) { ((v169 == v173)) } else { v164 };
																		v178 = v175;
																		break 'b64;
																	} else {
																		v178 = v164;
																		break 'b64;
																	}
																}
																v179 = if any(&v126) { v178 } else { v128 };
																v180 = bic_r(v126, v75);
																v181 = any(&v180);
																if v181 {
																	v184 = if any(&v180) { v127.wrapping_add(1u32) } else { v127 };
																	if v181 {
																		'b71: {
																			v187 = (v184 < v39);
																			if v187 {
																				v191 = if any(&v180) { ((!v179)) } else { v187 };
																				v194 = v191;
																				break 'b71;
																			} else {
																				v194 = v187;
																				break 'b71;
																			}
																		}
																		if v194 {
																			(v126, v127, v128) = (v180, v184, v179);
																			continue 'l58;
																		} else {
																			v138 = v179;
																			break 'b52;
																		}
																	} else {
																		v138 = v179;
																		break 'b52;
																	}
																} else {
																	v138 = v179;
																	break 'b52;
																}
															}
														} else {
															v138 = false;
															break 'b52;
														}
													} else {
														v138 = false;
														break 'b52;
													}
												}
												v139 = bic_r(v72, v75);
												if ((!v138)) {
													v198 = if any(&v139) { true } else { v74 };
													v199 = orr_r(v75, v139);
													(v100, v101) = (v199, v198);
													break 'b37;
												} else {
													(v100, v101) = (v75, v74);
													break 'b37;
												}
											} else {
												(v100, v101) = (v75, v74);
												break 'b37;
											}
										}
									} else {
										(v100, v101) = (v75, v74);
										break 'b37;
									}
								}
								v102 = bic_r(v72, v100);
								v103 = any(&v102);
								if v103 {
									v203 = if any(&v102) { v73.wrapping_add(1u32) } else { v73 };
									if v103 {
										if ((v203 < v62)) {
											(v72, v73, v74, v75) = (v102, v203, v101, v100);
											continue 'l20;
										} else {
											(v85, v86) = (v100, v101);
											break 'b19;
										}
									} else {
										(v85, v86) = (v100, v101);
										break 'b19;
									}
								} else {
									(v85, v86) = (v100, v101);
									break 'b19;
								}
							}
						} else {
							(v85, v86) = (v54, v53);
							break 'b19;
						}
					} else {
						(v85, v86) = (v54, v53);
						break 'b19;
					}
				}
				v87 = bic_r(v51, v85);
				v92 = if any(&v87) { v52.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62)))) } else { v52 };
				v93 = any(&v87);
				if v93 {
					v212 = if any(&v87) { v55.wrapping_add(1u32) } else { v55 };
					if v93 {
						if ((v212 < v19)) {
							(v51, v52, v53, v54, v55) = (v87, v92, v86, v85, v212);
							continue 'l11;
						} else {
							(v65, v66) = (v85, v86);
							break 'b12;
						}
					} else {
						(v65, v66) = (v85, v86);
						break 'b12;
					}
				} else {
					(v65, v66) = (v85, v86);
					break 'b12;
				}
			}
		} else {
			(v65, v66) = (v10, v15);
			break 'b12;
		}
	}
	v67 = bic_r(v3, v65);
	return (if any(&v67) { false } else { v66 });
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia439735bb5771fce(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v22: u32;
	v2 = k;
	v8 = a1.wrapping_add(24u32);
	v11 = (((a0.wrapping_add(((v8 as u64))) as u64)) as *const u32).read_unaligned();
	v13 = (((v11 as i32)) as u32);
	v15 = (v8 & ((18446744073709551608u64 as u32)));
	v17 = v15.wrapping_add(v13.wrapping_mul(8u32));
	v22 = (((a0.wrapping_add(((v17.wrapping_add(a2.wrapping_mul(776u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v22;
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia44c22e20f1af8a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i90c00888a1e4ac6d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4540af904eb633c(cx: Cx) {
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
	i23ba2fb987141182(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4a89f4c5215ab2b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v209: R<2>;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73728);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v124 = fla(cx.fp as u64 + 26880, 216);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v120, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v120, 216);
					v131 = fla(cx.fp as u64 + 33792, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20180, 216);
					v136 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v137 = fla(cx.fp as u64 + 35840, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 38144, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56832, 64);
					cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 41472, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						if0936ed57cb668ce(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						ie363e4f884b9d439(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44800, 360);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						i31ff3599f8ba7a49(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					} else {
						i322eb6f509b41e3a(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v170, v187, v192, v197);
						v209 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					}
				}
				i46187dfe70932d81(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v186, v155, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		id5a05fef5e27ffc3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

