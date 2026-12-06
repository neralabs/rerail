//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b4b46fea3a3983d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: bool, a5: u64, a6: u32, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v59: R<1>;
	let mut v50: R<2>;
	let mut v191: u64;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v126: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v151: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	'b3: {
		v3 = k;
		v25 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v28 = a0.wrapping_add(200u64);
		v29 = (fp as u64).wrapping_add(13824);
		core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
		v31 = (fp as u64).wrapping_add(13876);
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		v33 = (v32 == 2u32);
		if v33 {
			v35 = (fp as u64).wrapping_add(13868);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 1u32);
			v40 = v37;
			break 'b3;
		} else {
			v40 = v33;
			break 'b3;
		}
	}
	'b6: {
		if v40 {
			v42 = (fp as u64).wrapping_add(13864);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (v43 != 0u32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v40;
			break 'b6;
		}
	}
	'b9: {
		if v47 {
			v59 = a7;
			break 'b9;
		} else {
			v50 = fla((fp as u64).wrapping_add(10752), 4);
			v191 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v52 = i36f84062a7b312af(cx, fp.wrapping_add(13824), v3, splat64(a0 as u64), a1, a2, a3, v191);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v3, v54);
			v56 = bic_r(v3, v55);
			v57 = any(&v56);
			if v57 {
				v61 = (fp as u64).wrapping_add(19456);
				core::ptr::copy((v28 as u64) as *const u8, (v61 as u64) as *mut u8, 56);
				v63 = (((v61 as u64)) as *const u64).read_unaligned();
				v64 = (fp as u64).wrapping_add(19488);
				v65 = (((v64 as u64)) as *const u32).read_unaligned();
				v66 = add_r(splat(v65 as u32), a3);
				v70 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v63 as u64))) as *const u32, v66.0[r], v56.0[r])));
				v71 = ic40392be0397b996(cx, fp.wrapping_add(22016), v56, a0, v70);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v56);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = i5cbde5dde234a015(cx, fp.wrapping_add(13824), v56, a0);
				v78 = ldg_u32_o((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v56, v52), 1);
				(v81, v82, v83, v84, v85) = (v56, v78, v55, a7, a7);
				'l12: loop {
					'b17: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b22: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i7b54f2d28efd3a52(cx, fp.wrapping_add(13824), v96, splat64(a0 as u64), a1, a2, v71, v100);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										if ((v75 != 0u64)) {
											{ let b = bits(&v103); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v75.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v111 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v112 = mul_r(splat(4u32 as u32), v100);
									v117 = lda_u32(add64(v71, add64(v111, cat_w(v112, R([vdupq_n_u32(0); 1])))), v96);
									v119 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v117.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v120 = and_r(v96, v119);
									v121 = bic_r(v96, v120);
									v122 = bic_r(v121, v83);
									v123 = any(&v122);
									if v123 {
										'b28: {
											core::ptr::copy((v28 as u64) as *const u8, (v29 as u64) as *mut u8, 56);
											v130 = (((v31 as u64)) as *const u32).read_unaligned();
											v131 = (v130 == 4u32);
											if v131 {
												v140 = (fp as u64).wrapping_add(13868);
												v141 = (((v140 as u64)) as *const u32).read_unaligned();
												v143 = bsl_r(v122, splat(if ((v141 == 1u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
												v146 = v143;
												break 'b28;
											} else {
												v146 = splat(if v131 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v147 = v146;
											v148 = and_r(v122, v147);
											v149 = any(&v148);
											if v149 {
												v151 = ibf86343aaae0c354(cx, fp.wrapping_add(13824), v148, v71, v100, v74);
												v154 = bsl_r(v148, lt64s(splat64(((v27 as i64)) as u64), v151), v146);
												v157 = v154;
												break 'b33;
											} else {
												v157 = v146;
												break 'b33;
											}
										}
										v158 = v157;
										v159 = and_r(v122, v158);
										v160 = orr_r(v120, v159);
										v161 = bic_r(v122, v160);
										v162 = bic_r(v161, v83);
										v163 = any(&v162);
										if v163 {
											v165 = i1ec232f3b9dd5265(cx, fp.wrapping_add(13824), v162, splat64(a0 as u64), a1, a2, v71, v100);
											v167 = ceq_r(v165, R([vdupq_n_u32(0); 1]));
											v168 = and_r(v162, v167);
											v169 = orr_r(v160, v168);
											v170 = bic_r(v162, v169);
											v171 = bic_r(v170, v83);
											v172 = any(&v171);
											if v172 {
												v176 = i1768254718fc8eee(cx, fp.wrapping_add(13824), v171, a0, a1, a2, orr_r(v100, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a5, a6, v84);
												v177 = bsl_r(v171, v176, v84);
												if a4 {
													v180 = bsl_r(v171, v176, v85);
													v181 = orr_r(v83, v171);
													(v134, v135, v136) = (v181, v177, v180);
													break 'b27;
												} else {
													(v134, v135, v136) = (v83, v177, v85);
													break 'b27;
												}
											} else {
												(v134, v135, v136) = (v83, v84, v85);
												break 'b27;
											}
										} else {
											(v134, v135, v136) = (v83, v84, v85);
											break 'b27;
										}
									} else {
										(v134, v135, v136) = (v83, v84, v85);
										break 'b27;
									}
								}
								v137 = bic_r(v96, v134);
								v138 = any(&v137);
								if v138 {
									v184 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(16 * r))));
									v185 = add_r(v184, v112);
									v188 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v137, v185), 1);
									(v81, v82, v83, v84, v85) = (v137, v188, v134, v135, v136);
									continue 'l12;
								} else {
									(v88, v89, v90) = (v134, v135, v136);
									break 'b17;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b17;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b17;
						}
					}
					v91 = bic_r(v56, v88);
					v92 = bsl_r(v91, v89, v90);
					v59 = v92;
					break 'b9;
				}
			} else {
				v59 = a7;
				break 'b9;
			}
		}
	}
	return v59;
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b9af93486f57e17(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v14: u32;
	let mut v15: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u32;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: u32;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = 0i64;
		v27 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = and_r(a2, splat(255u32 as u32));
		v36 = and_r(R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v40 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(253u32 as u32));
		v41 = and_r(v1, v40);
		v42 = any(&v41);
		if v42 {
			v44 = add_r(splat(4u32 as u32), v34);
			v46 = (((v29.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v46 as u32), a1), v44)));
			v53 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v41, v50), 1);
			v55 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v53));
			v58 = ldg_u64_o((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v41, v55), 1);
			v59 = v58;
			(v62, v63) = (v41, v59);
			break 'b3;
		} else {
			(v62, v63) = (v9, splat64(v15 as u64));
			break 'b3;
		}
	}
	'b8: {
		v64 = bic_r(v1, v62);
		v65 = any(&v64);
		if v65 {
			'b9: {
				v67 = v29.wrapping_add(324u64);
				v68 = (((v67 as u64)) as *const u32).read_unaligned();
				v72 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v68 as u32), a1), splat(0u32 as u32))));
				v75 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v64, v72), 1);
				v76 = iad4a9c4329164e4b(cx, fp.wrapping_add(12288), v64, v31, v75, v34);
				v77 = add_r(v76, splat(4u32 as u32));
				v80 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v64, v77), 1);
				v81 = i1388bd71e9c74a47(cx, fp.wrapping_add(12288), v64, v33, v80);
				v82 = add_r(v76, splat(12u32 as u32));
				v84 = add64(splat64(v31 as u64), cat_w(v82, R([vdupq_n_u32(0); 1])));
				v85 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v64, v82), 1);
				v89 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v85.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v90 = and_r(v64, v89);
				v91 = bic_r(v64, v89);
				v92 = any(&v90);
				if v92 {
					v98 = i199fc06f841c2929(cx, fp.wrapping_add(12288), v90, v33, a0.wrapping_add(200u64), v81);
					v101 = v98;
					break 'b9;
				} else {
					v101 = splat(v14 as u32);
					break 'b9;
				}
			}
			'b12: {
				v102 = bsl_r(v91, splat(4294967295u32 as u32), v101);
				v104 = cne_r(v102, splat(4294967295u32 as u32));
				v105 = and_r(v64, v104);
				v106 = any(&v105);
				if v106 {
					v108 = a0.wrapping_add(200u64);
					v109 = (fp as u64).wrapping_add(17920);
					core::ptr::copy((v108 as u64) as *const u8, (v109 as u64) as *mut u8, 56);
					v111 = (((v109 as u64)) as *const u64).read_unaligned();
					v112 = (fp as u64).wrapping_add(17952);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = add_r(splat(v113 as u32), v102);
					v118 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v111 as u64))) as *const u32, v114.0[r], v105.0[r])));
					v119 = ic40392be0397b996(cx, fp.wrapping_add(20480), v105, a0, v118);
					v120 = add_r(splat(4u32 as u32), v34);
					v121 = (((v67 as u64)) as *const u32).read_unaligned();
					v125 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v121 as u32), a1), v120)));
					v128 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v105, v125), 1);
					v129 = ibf86343aaae0c354(cx, fp.wrapping_add(12288), v105, v119, v128, v36);
					v130 = bsl_w(v105, v129, v63);
					v131 = orr_r(v62, v105);
					(v134, v135) = (v131, v130);
					break 'b12;
				} else {
					(v134, v135) = (v62, v63);
					break 'b12;
				}
			}
			v136 = bic_r(v64, v134);
			v137 = any(&v136);
			if v137 {
				'b17: {
					v139 = (((v67 as u64)) as *const u32).read_unaligned();
					v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), a1), splat(2u32 as u32))));
					v146 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v136, v143), 1);
					v147 = v146;
					v148 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v136, v82), 1);
					v151 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v152 = v151;
					v153 = and_r(v136, v152);
					v154 = any(&v153);
					if v154 {
						v157 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v153, v82), 1);
						v161 = bsl_r(v153, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v157.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v151);
						v164 = v161;
						break 'b17;
					} else {
						v164 = v151;
						break 'b17;
					}
				}
				'b20: {
					v165 = v164;
					v166 = and_r(v136, v165);
					v168 = bsl_r(v166, sub_r(R([vdupq_n_u32(0); 1]), v147), v147);
					v169 = add_r(splat(4u32 as u32), v34);
					v170 = (((v67 as u64)) as *const u32).read_unaligned();
					v174 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v170 as u32), a1), v169)));
					v177 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v136, v174), 1);
					v178 = a0.wrapping_add(200u64);
					v179 = i8de5b872963b02e8(cx, fp.wrapping_add(12288), v136, v33, v178, v81);
					v181 = cne_r(and_r(v177, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v184 = and_r(v181, cne_r(v179, splat(4294967295u32 as u32)));
					v185 = and_r(v136, v184);
					v186 = any(&v185);
					if v186 {
						v188 = i4ddfaa2ad11c59a8(cx, fp.wrapping_add(12288), v185, a0, v178, v179, v177, v36);
						v189 = bsl_w(v185, v188, v135);
						v190 = orr_r(v134, v185);
						(v193, v194) = (v190, v189);
						break 'b20;
					} else {
						(v193, v194) = (v134, v135);
						break 'b20;
					}
				}
				v195 = bic_r(v136, v193);
				v196 = any(&v195);
				if v196 {
					v198 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v195, v82), 1);
					v201 = i17db41554e1bf16f(cx, fp.wrapping_add(12288), v195, a0, a1, v81, and_r(R(core::array::from_fn(|r| vshlq_u32(v198.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v168);
					v202 = i4c3fd195447885db(cx, fp.wrapping_add(12288), v195, a0, v33, v81, v201, v177, v36);
					v203 = bsl_w(v195, v202, v194);
					v95 = v203;
					break 'b8;
				} else {
					v95 = v194;
					break 'b8;
				}
			} else {
				v95 = v135;
				break 'b8;
			}
		} else {
			v95 = v63;
			break 'b8;
		}
	}
	return v95;
}

/// `pl_fold`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bd0c4d26795eb6e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: R<1>) {
	let mut v10: R<1>;
	let mut v48: R<1>;
	let mut v50: u32;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v135: R<2>;
	let mut v285: R<1>;
	let mut v286: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v287: bool;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v188: R<2>;
	let mut v204: R<1>;
	let mut v205: u32;
	let mut v206: R<1>;
	let mut v191: R<2>;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v308: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v207: bool;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v316: u32;
	let mut v319: R<1>;
	let mut v323: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v209: R<1>;
	let mut v282: u32;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v348: R<2>;
	let mut v571: u64;
	let mut v349: R<2>;
	let mut v572: u64;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v346: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v367: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v429: R<1>;
	let mut v247: u32;
	let mut v268: R<2>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v372: bool;
	let mut v431: R<1>;
	let mut v434: R<2>;
	let mut v435: R<1>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v457: R<1>;
	let mut v458: u32;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v374: R<1>;
	let mut v461: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v463: R<2>;
	let mut v464: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v483: R<1>;
	let mut v484: u32;
	let mut v485: R<1>;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<2>;
	let mut v500: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v406: R<1>;
	let mut v407: u32;
	let mut v408: R<2>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v501: R<1>;
	let mut v502: bool;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: bool;
	let mut v549: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: u32;
	let mut v560: R<2>;
	let mut v562: R<1>;
	let mut v565: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v418: R<1>;
	let mut v566: R<1>;
	v10 = k;
	v48 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v50 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v52 = add_r(splat(v50 as u32), mul_r(splat(4u32 as u32), a4));
	v55 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v52), 1);
	v56 = add_r(v48, splat(416u32 as u32));
	v58 = add64(splat64(a3 as u64), cat_w(v56, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v56); stj_u32(v10, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v60 = add_r(v55, splat(16u32 as u32));
	v63 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v60), 1);
	v64 = add_r(v55, splat(20u32 as u32));
	v67 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v64), 1);
	v68 = add_r(v55, splat(36u32 as u32));
	v71 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v68), 1);
	v72 = add_r(v55, splat(24u32 as u32));
	v75 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v10, v72), 1);
	v76 = ceq_r(v67, splat(0u32 as u32));
	v77 = v76;
	v78 = bic_r(v10, v77);
	v81 = add_r(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), v71)), splat(12u32 as u32));
	v84 = ldg_u32_o(base_on(&v78, 0u64.wrapping_add((a1 as u64))), ix_on(v78, v81), 1);
	v87 = orr_r(v76, cne_r(v84, splat(0u32 as u32)));
	v88 = and_r(v10, v87);
	v89 = bic_r(v10, v88);
	v90 = any(&v89);
	if v90 {
		'b5: {
			v92 = fla((fp as u64).wrapping_add(9472), 64);
			v93 = (l64(a0)[first(&v89) & 15] as u64);
			v95 = eq64(a0, splat64(v93 as u64));
			v96 = bic_r(v89, v95);
			v97 = any(&v96);
			if v97 {
				v100 = (fp as u64).wrapping_add(9472);
				v101 = (fp as u64).wrapping_add(28672);
				icd86aa9f70e0dd21(cx, fp.wrapping_add(17920), v89, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), a4, v55, v100.wrapping_sub(v101));
				break 'b5;
			} else {
				v105 = (fp as u64).wrapping_add(9472);
				v106 = (fp as u64).wrapping_add(28672);
				i0d38b234541f7180(cx, fp.wrapping_add(17920), v89, v93, a1, a2, a3, a4, v55, v105.wrapping_sub(v106));
				break 'b5;
			}
		}
		v111 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(24u64)) as *const u8, iota(0), 64);
		v113 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(32u64)) as *const u8, iota(0), 64);
		v115 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 64);
		v116 = add_r(v48, splat(424u32 as u32));
		v117 = add_r(v116, splat(0u32 as u32));
		v120 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v117), 1);
		v122 = ne64(cat_w(v120, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
		v123 = add_r(v116, splat(4u32 as u32));
		v126 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v123), 1);
		v127 = add_r(v55, splat(48u32 as u32));
		(v129, v130, v131, v132) = (v89, 0u32, splat64(0u64 as u64), v127);
		'l6: loop {
			'b11: {
				v133 = any(&v129);
				if v133 {
					v137 = clt_r(splat(v130 as u32), v75);
					v138 = (v130 < 64u32);
					v140 = and_r(v137, splat(if v138 { u32::MAX } else { 0 }));
					v141 = and_r(v129, v140);
					v142 = any(&v141);
					if v142 {
						'b15: {
							if v138 {
								v147 = 4u32.wrapping_mul(v130);
								v148 = add_r(v116, splat(v147 as u32));
								v151 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v148), 1);
								v152 = cat_w(v151, R([vdupq_n_u32(0); 1]));
								v155 = v152;
								break 'b15;
							} else {
								v155 = splat64(0u64 as u64);
								break 'b15;
							}
						}
						'b24: {
							v156 = add_r(v48, splat(680u32 as u32));
							v157 = 4u32.wrapping_mul(v130);
							v158 = add_r(v156, splat(v157 as u32));
							v161 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v141, v158), 1);
							v162 = cat_w(v161, R([vdupq_n_u32(0); 1]));
							v164 = lt64(splat64(0u64 as u64), v155);
							v165 = and_r(v141, v164);
							v166 = any(&v165);
							if v166 {
								v168 = add64(v155, v162);
								v170 = v131;
								v171 = add64(v170, v168);
								v173 = lt64(v171, v170);
								v174 = bic_r(v165, v173);
								v176 = bsl_w(v165, bsl_w(v174, v171, splat64(18446744073709551615u64 as u64)), v131);
								v177 = add_r(v132, splat(16u32 as u32));
								v180 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v177), 1);
								v182 = sx64(v180);
								v183 = add_r(v132, splat(20u32 as u32));
								v186 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v165, v183), 1);
								v188 = sx64(v186);
								(v204, v205, v206) = (v165, 0u32, splat(4294967295u32 as u32));
								'l23: loop {
									'b36: {
										v207 = any(&v204);
										if v207 {
											v216 = clt_r(splat(v205 as u32), v115);
											v219 = and_r(v216, ceq_r(v206, splat(4294967295u32 as u32)));
											v220 = and_r(v204, v219);
											v221 = any(&v220);
											if v221 {
												'b46: {
													v224 = i1e16f8aef2f9167b(cx, fp.wrapping_add(17920), v220, a0, v111, v113, splat(v205 as u32));
													v225 = add64(a0, splat64(180u64 as u64));
													v226 = lda_u32(v225, v220);
													v227 = i3ac9682f227bf7b3(cx, fp.wrapping_add(25600), v220, a0, v226, v224, splat(2u32 as u32));
													v228 = eq64(v227, v182);
													v229 = v228;
													v230 = and_r(v220, v229);
													v231 = any(&v230);
													if v231 {
														v234 = lda_u32(v225, v230);
														v235 = i3ac9682f227bf7b3(cx, fp.wrapping_add(25600), v230, a0, v234, v224, splat(3u32 as u32));
														v237 = bsl_r(v230, eq64(v235, v188), v228);
														v240 = v237;
														break 'b46;
													} else {
														v240 = v228;
														break 'b46;
													}
												}
												v241 = v240;
												v242 = and_r(v220, v241);
												v243 = bsl_r(v242, splat(v205 as u32), v206);
												v244 = bic_r(v220, v88);
												v245 = any(&v244);
												if v245 {
													v247 = v205.wrapping_add(1u32);
													(v204, v205, v206) = (v244, v247, v243);
													continue 'l23;
												} else {
													v209 = v243;
													break 'b36;
												}
											} else {
												v209 = v206;
												break 'b36;
											}
										} else {
											v209 = v206;
											break 'b36;
										}
									}
									v210 = bic_r(v165, v88);
									v212 = cne_r(v209, splat(4294967295u32 as u32));
									v213 = and_r(v210, v212);
									v214 = any(&v213);
									if v214 {
										'b54: {
											v250 = add_r(v48, splat(936u32 as u32));
											v252 = add_r(v250, mul_r(splat(8u32 as u32), v209));
											v254 = add64(splat64(a3 as u64), cat_w(v252, R([vdupq_n_u32(0); 1])));
											v255 = v130.wrapping_add(1u32);
											if ((v255 < 64u32)) {
												v259 = 4u32.wrapping_mul(v255);
												v260 = add_r(v116, splat(v259 as u32));
												v263 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v213, v260), 1);
												v264 = cat_w(v263, R([vdupq_n_u32(0); 1]));
												v267 = v264;
												break 'b54;
											} else {
												v267 = splat64(0u64 as u64);
												break 'b54;
											}
										}
										v268 = i50800e5a39d5359d(cx, fp.wrapping_add(17920), v213, v267, 65536u64);
										{ let i = words1(v252); stj_u64(v213, bsl_w(v213, { let w0 = l64(v268); let w1 = l64(v155); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v271 = add_r(v48, splat(1448u32 as u32));
										v273 = add_r(v271, mul_r(splat(4u32 as u32), v209));
										v275 = add64(splat64(a3 as u64), cat_w(v273, R([vdupq_n_u32(0); 1])));
										v276 = add_r(v132, splat(28u32 as u32));
										v279 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v213, v276), 1);
										{ let i = words1(v273); stj_u32(v213, v279, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v191 = v176;
										break 'b24;
									} else {
										v191 = v176;
										break 'b24;
									}
								}
							} else {
								v191 = v131;
								break 'b24;
							}
						}
						v192 = add_r(v132, splat(8u32 as u32));
						v195 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v141, v192), 1);
						v200 = bsl_r(v141, add_r(v132, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v195)))), v132);
						v201 = bic_r(v141, v88);
						v202 = any(&v201);
						if v202 {
							v282 = v130.wrapping_add(1u32);
							(v129, v130, v131, v132) = (v201, v282, v191, v200);
							continue 'l6;
						} else {
							v135 = v191;
							break 'b11;
						}
					} else {
						v135 = v131;
						break 'b11;
					}
				} else {
					v135 = v131;
					break 'b11;
				}
			}
			(v285, v286) = (v89, 0u32);
			'l14: loop {
				'b22: {
					v287 = any(&v285);
					if v287 {
						v294 = clt_r(splat(v286 as u32), add_r(v75, splat(1u32 as u32)));
						v297 = and_r(v294, splat(if ((v286 < 64u32)) { u32::MAX } else { 0 }));
						v298 = and_r(v285, v297);
						v299 = any(&v298);
						if v299 {
							v302 = 4u32.wrapping_mul(v286);
							v303 = add_r(v116, splat(v302 as u32));
							{ let i = words1(v303); stj_u32(v298, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v308 = add_r(add_r(v48, splat(680u32 as u32)), splat(v302 as u32));
							{ let i = words1(v308); stj_u32(v298, splat(0u32 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v312 = bic_r(v298, v88);
							v313 = any(&v312);
							if v313 {
								v316 = v286.wrapping_add(1u32);
								(v285, v286) = (v312, v316);
								continue 'l14;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v289 = v122;
					v290 = and_r(v89, v289);
					v291 = any(&v290);
					if v291 {
						v319 = add_r(v48, splat(420u32 as u32));
						stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v319, 1, v290, v126);
						v323 = add_r(v48, splat(408u32 as u32));
						stg_u64_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v323, 1, v290, v135);
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b45: {
					v329 = add_r(v48, splat(16u32 as u32));
					v332 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v89, v329), 1);
					v334 = ceq_r(v332, splat(0u32 as u32));
					v335 = and_r(v89, v334);
					v336 = bic_r(v89, v334);
					v337 = any(&v335);
					if v337 {
						'b49: {
							v340 = cne_r(v63, splat(4294967295u32 as u32));
							v341 = and_r(v335, v340);
							v342 = any(&v341);
							if v342 {
								v348 = fla((fp as u64).wrapping_add(15360), 4);
								v571 = (fp as u64).wrapping_add(15360);
								v349 = fla((fp as u64).wrapping_add(15616), 4);
								v572 = (fp as u64).wrapping_add(15616);
								v350 = i2a62bb063b203967(cx, fp.wrapping_add(17920), v341, a0, v92, v63, v571, v572);
								v351 = cne_r(v350, splat(4294967295u32 as u32));
								v352 = v351;
								v353 = and_r(v341, v352);
								v354 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r))));
								v356 = and_r(v351, cne_r(v354, splat(4294967295u32 as u32)));
								v357 = v356;
								v358 = and_r(v341, v357);
								v359 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r))));
								v360 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r))));
								v363 = bsl_r(v341, and_r(v356, cne_r(v359, v360)), splat(if false { u32::MAX } else { 0 }));
								v366 = v363;
								break 'b49;
							} else {
								v366 = splat(if false { u32::MAX } else { 0 });
								break 'b49;
							}
						}
						v367 = fla((fp as u64).wrapping_add(15360), 4);
						{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v335, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						(v370, v371) = (v335, v366);
						'l55: loop {
							'b66: {
								v372 = any(&v370);
								if v372 {
									v380 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r))));
									v381 = clt_r(v380, v115);
									v384 = and_r(v381, ceq_r(v371, R([vdupq_n_u32(0); 1])));
									v385 = and_r(v370, v384);
									v386 = any(&v385);
									if v386 {
										'b74: {
											v389 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r))));
											v390 = cne_r(v389, v63);
											v391 = v390;
											v392 = and_r(v385, v391);
											v393 = any(&v392);
											if v393 {
												v396 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r))));
												v397 = i1fb6bcd0c30dc61d(cx, fp.wrapping_add(17920), v392, a0, v92, v396);
												v398 = bsl_r(v392, v397, v390);
												v401 = v398;
												break 'b74;
											} else {
												v401 = v390;
												break 'b74;
											}
										}
										'b86: {
											v402 = v401;
											v403 = and_r(v385, v402);
											v404 = any(&v403);
											if v404 {
												v406 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r))));
												v407 = (((fp as u64).wrapping_add(15360).wrapping_add(first(&v403) as u64 * 4)) as *const u32).read_unaligned();
												v408 = i62307f870239a311(cx, fp.wrapping_add(17920), v403, a0, v92, v407);
												v410 = bsl_r(v403, lt64(splat64(0u64 as u64), v408), v401);
												v413 = v410;
												break 'b86;
											} else {
												v413 = v401;
												break 'b86;
											}
										}
										v414 = bsl_r(v385, v413, v371);
										v415 = bic_r(v385, v88);
										v416 = any(&v415);
										if v416 {
											v418 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r))));
											{ let v = add_r(v418, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v415, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											(v370, v371) = (v415, v414);
											continue 'l55;
										} else {
											v374 = v414;
											break 'b66;
										}
									} else {
										v374 = v371;
										break 'b66;
									}
								} else {
									v374 = v371;
									break 'b66;
								}
							}
							v375 = bic_r(v335, v88);
							v376 = v374;
							v377 = and_r(v375, v376);
							v378 = bsl_r(v377, splat(1u32 as u32), splat(0u32 as u32));
							v345 = v378;
							break 'b45;
						}
					} else {
						v345 = splat(0u32 as u32);
						break 'b45;
					}
				}
				'b58: {
					v346 = any(&v336);
					if v346 {
						v424 = cne_r(v332, splat(4u32 as u32));
						v425 = and_r(v336, v424);
						v426 = any(&v425);
						if v426 {
							v431 = add_r(v48, splat(408u32 as u32));
							v434 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v425, v431), 1);
							v435 = add_r(v48, splat(0u32 as u32));
							v438 = ldg_u64_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v425, v435), 1);
							v439 = v438;
							v440 = add_r(v48, splat(420u32 as u32));
							v443 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v425, v440), 1);
							v444 = cat_w(v443, R([vdupq_n_u32(0); 1]));
							v445 = v439;
							v447 = lt64(splat64(1u64 as u64), v444);
							v448 = bic_r(v425, v447);
							v450 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(17920), v425, v445, bsl_w(v448, splat64(1u64 as u64), v444));
							v452 = lt64(splat64(1u64 as u64), v434);
							v453 = bic_r(v425, v452);
							v454 = bsl_w(v453, splat64(1u64 as u64), v434);
							(v457, v458, v459, v460) = (v425, 0u32, v454, splat(if false { u32::MAX } else { 0 }));
							'l61: loop {
								'b73: {
									v461 = any(&v457);
									if v461 {
										v469 = clt_r(splat(v458 as u32), v115);
										v470 = and_r(v457, v469);
										v471 = any(&v470);
										if v471 {
											'b83: {
												v474 = i1fb6bcd0c30dc61d(cx, fp.wrapping_add(17920), v470, a0, v92, splat(v458 as u32));
												v476 = ceq_r(v474, R([vdupq_n_u32(0); 1]));
												v477 = and_r(v470, v476);
												v478 = bic_r(v470, v477);
												v479 = bic_r(v478, v88);
												v480 = any(&v479);
												if v480 {
													'b87: {
														v483 = add_r(v48, splat(152u32 as u32));
														v484 = 4u32.wrapping_mul(v458);
														v485 = add_r(v483, splat(v484 as u32));
														v488 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v479, v485), 1);
														v489 = cat_w(v488, R([vdupq_n_u32(0); 1]));
														v490 = i62307f870239a311(cx, fp.wrapping_add(17920), v479, a0, v92, v458);
														v491 = lt64(splat64(0u64 as u64), v489);
														v494 = and_r(v491, lt64(v489, v490));
														v495 = and_r(v479, v494);
														v496 = any(&v495);
														if v496 {
															v504 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(17920), v495, v459, v490);
															v506 = bsl_w(v495, bsl_w(v495, { let w0 = l64(v504); let w1 = l64(v489); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v459);
															v509 = v506;
															break 'b87;
														} else {
															v509 = v459;
															break 'b87;
														}
													}
													v510 = eq64(v434, splat64(0u64 as u64));
													v511 = v510;
													v512 = and_r(v479, v511);
													v514 = add_r(add_r(v48, splat(88u32 as u32)), splat(v458 as u32));
													v517 = ld_u8(base_on(&v512, 0u64.wrapping_add((a3 as u64))), ix_on(v512, v514), 1);
													v520 = and_r(v510, cne_r(v517, splat(0u32 as u32)));
													v521 = v520;
													v522 = and_r(v479, v521);
													v524 = lt64(splat64(1u64 as u64), v489);
													v525 = bic_r(v522, v524);
													v530 = and_r(v520, ge64(v490, mul64(splat64(2u64 as u64), bsl_w(v525, splat64(1u64 as u64), v489))));
													v531 = and_r(v479, v530);
													v532 = bsl_r(v531, splat(if true { u32::MAX } else { 0 }), v460);
													(v499, v500) = (v509, v532);
													break 'b83;
												} else {
													(v499, v500) = (v459, v460);
													break 'b83;
												}
											}
											v501 = bic_r(v470, v88);
											v502 = any(&v501);
											if v502 {
												v534 = v458.wrapping_add(1u32);
												(v457, v458, v459, v460) = (v501, v534, v499, v500);
												continue 'l61;
											} else {
												(v463, v464) = (v499, v500);
												break 'b73;
											}
										} else {
											(v463, v464) = (v459, v460);
											break 'b73;
										}
									} else {
										(v463, v464) = (v459, v460);
										break 'b73;
									}
								}
								v465 = bic_r(v425, v88);
								v466 = any(&v465);
								if v466 {
									'b92: {
										v537 = and_r(v465, v289);
										v538 = any(&v537);
										if v538 {
											'b95: {
												v541 = lt64(v450, splat64(250u64 as u64));
												v543 = and_r(v541, ge64(v434, splat64(250u64 as u64)));
												v544 = v543;
												v545 = bic_r(v537, v544);
												v546 = any(&v545);
												if v546 {
													v560 = ie4dbd04d72b851c2(cx, fp.wrapping_add(17920), v545, 8u64, v450);
													v562 = bsl_r(v545, lt64(v560, v434), v543);
													v565 = v562;
													break 'b95;
												} else {
													v565 = v543;
													break 'b95;
												}
											}
											v566 = bsl_r(v537, v565, v122);
											v549 = v566;
											break 'b92;
										} else {
											v549 = v122;
											break 'b92;
										}
									}
									v550 = v549;
									v551 = and_r(v465, v550);
									v552 = bic_r(v465, v550);
									v553 = bsl_r(v551, splat(2u32 as u32), v345);
									v556 = orr_r(ge64(v463, splat64(250u64 as u64)), v464);
									v557 = and_r(v552, v556);
									v558 = bsl_r(v557, splat(1u32 as u32), v553);
									v429 = v558;
									break 'b58;
								} else {
									v429 = v345;
									break 'b58;
								}
							}
						} else {
							v429 = v345;
							break 'b58;
						}
					} else {
						v429 = v345;
						break 'b58;
					}
				}
				if v90 {
					{ let i = words1(v56); stj_u32(v89, v429, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		}
	} else {
		return ;
	}
}

/// `rr_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6beee8eb695f5c58(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v26: u64;
	v1 = k;
	v7 = (fp as u64).wrapping_add(512);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(((v7 as u64)) as *mut u64).write_unaligned(v9);
	v11 = (fp as u64).wrapping_add(520);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = idb8ee417ebc7cac8(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	(((v11 as u64)) as *mut u32).write_unaligned(v16);
	v18 = (fp as u64).wrapping_add(524);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = if494ba437060d6b2(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	(((v18 as u64)) as *mut u32).write_unaligned(v21);
	v23 = (fp as u64).wrapping_add(528);
	(((v23 as u64)) as *mut u8).write_unaligned((false as u8));
	v25 = (fp as u64).wrapping_add(1536);
	v26 = a2.wrapping_add(v25);
	core::ptr::copy((v7 as u64) as *const u8, (v26 as u64) as *mut u8, 24);
	return ;
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c02ca6a3167e134(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<1>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v155: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v165: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v166: u64;
	let mut v145: u32;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v140 = (((((v137 as u64)) as u64)).count_ones() as u64);
				v142 = v90.wrapping_add(((v140 as u32)));
				v143 = any(&v5);
				if v143 {
					v145 = v89.wrapping_add(8u32);
					if v143 {
						if ((v145 < v81)) {
							(v89, v90) = (v145, v142);
							continue 'l15;
						} else {
							v94 = v142;
							break 'b16;
						}
					} else {
						v94 = v142;
						break 'b16;
					}
				} else {
					v94 = v142;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v155 = v106;
			break 'b22;
		} else {
			v155 = v42;
			break 'b22;
		}
	}
	'b28: {
		v156 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v155, 2u32);
		v158 = v83.wrapping_add(((v156 as u32)));
		v160 = v158.wrapping_add(v94.wrapping_mul(v103));
		if ((v160 < v42)) {
			v165 = v160;
			break 'b28;
		} else {
			v165 = v42;
			break 'b28;
		}
	}
	'b35: {
		v166 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v165, 8u32);
		if ((v103 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b35;
		} else {
			v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b35;
		}
	}
	return ((v166 & v176));
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c140b32f551c60a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = i21040f0bd91e35cb(cx, fp.wrapping_add(10752), v2, a0, v22, v35);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v45); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 1]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v56); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i3b749383e63136f7(cx, fp.wrapping_add(10752), v72, a0, a1, a2);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 1])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v82); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 1])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	stg_u32_o((0u64.wrapping_add((v18 as u64))) as *mut u8, v89, 1, v2, bsl_r(v93, splat(4294967295u32 as u32), v36));
	return ;
}

/// `consolidate_rowsout_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c21bce480cd40a1(cx: Cx) {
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
	i21daa518ab144862(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c25d2a09c2d209a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v26: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 368);
			v18 = fla((fp as u64).wrapping_add(19968), 368);
			v19 = (fp as u64).wrapping_add(19968);
			v20 = (fp as u64).wrapping_add(63488);
			ia324e76e9192b00f(cx, fp.wrapping_add(32768), v0, a0, v13, 0u32, a1, 1u32, a2, v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v24 = i6762f5695dc5b91b(cx, fp.wrapping_add(32768), v0, v17);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = i13f4098c0e7fe519(cx, fp.wrapping_add(32768), v35, a0, splat(v13 as u32), v29, splat(2u32 as u32));
							v40 = eq64(v39, splat64(a3 as u64));
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = i13f4098c0e7fe519(cx, fp.wrapping_add(32768), v42, a0, splat(v13 as u32), v29, splat(3u32 as u32));
								v48 = bsl_r(v42, eq64(v46, splat64(a4 as u64)), v40);
								v51 = v48;
								break 'b11;
							} else {
								v51 = v40;
								break 'b11;
							}
						}
						v52 = v51;
						v53 = and_r(v35, v52);
						v55 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
						if v36 {
							v57 = i6762f5695dc5b91b(cx, fp.wrapping_add(32768), v35, v17);
							(v28, v29, v30) = (v35, v57, v55);
							continue 'l4;
						} else {
							v26 = v55;
							break 'b3;
						}
					} else {
						v26 = v30;
						break 'b3;
					}
				} else {
					v26 = v30;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `order_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c5358406f96f915(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v38: bool;
	let mut v28: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: bool;
	'b3: {
		v1 = k;
		v11 = (fp as u64).wrapping_add(12032);
		v12 = (fp as u64).wrapping_add(31744);
		ie69160b75187ce92(cx, fp.wrapping_add(17408), v1, a0, a1, a2, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v11.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = icf4e1a1928d3c175(cx, fp.wrapping_add(17408), v1, a0, v20);
		v23 = v21.wrapping_add(((v18 as u64)));
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((v24 >= v16)) {
			v38 = false;
			break 'b3;
		} else {
			v28 = 16u32.wrapping_mul(v24);
			(((v23 as u64)) as *mut u32).write_unaligned(v28);
			v32 = v21.wrapping_add(((v18.wrapping_add(4u32) as u64)));
			v33 = (((v32 as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(((v33 ^ 1u32)));
			v36 = (v28 < v16);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `semi_change_semi_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8f48187c78f2a8(cx: Cx) {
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
	i90adb3b515cfe0bc(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `blooms_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cad8e42b8aaccad(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20) = (v1, 0u32, splat(0u32 as u32));
			'l3: loop {
				v21 = any(&v18);
				if v21 {
					v24 = lda_u32(add64(a0, splat64(24u64 as u64)), v18);
					v26 = clt_r(splat(v19 as u32), v24);
					v27 = and_r(v18, v26);
					v28 = any(&v27);
					if v28 {
						v35 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v19.wrapping_mul(16u32)) as u64)) as u64)), v27);
						v37 = ceq_r(v35, splat(16u32 as u32));
						v38 = bic_r(v27, v37);
						v41 = bsl_r(v27, add_r(v20, bsl_r(v38, splat(0u32 as u32), splat(1u32 as u32))), v20);
						if v28 {
							v44 = v19.wrapping_add(1u32);
							(v18, v19, v20) = (v27, v44, v41);
							continue 'l3;
						} else {
							v16 = v41;
							break 'b4;
						}
					} else {
						v16 = v20;
						break 'b4;
					}
				} else {
					v16 = v20;
					break 'b4;
				}
			}
		} else {
			v14 = i224c20f21a38bc26(cx, fp.wrapping_add(0), v1, v7);
			v16 = splat(v14 as u32);
			break 'b4;
		}
	}
	return v16;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cdfc8d571aca20d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v24 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v25 = (v24 == 16u32);
					if v25 {
						v35 = bsl_r(v15, sub_r(v17, splat(1u32 as u32)), v17);
						v37 = bsl_r(v15, ceq_r(v17, splat(0u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						(v40, v41) = (v37, v35);
						break 'b7;
					} else {
						(v40, v41) = (splat(if v25 { u32::MAX } else { 0 }), v17);
						break 'b7;
					}
				}
				v42 = v40;
				v43 = and_r(v15, v42);
				v44 = bsl_r(v43, splat(v16 as u32), v18);
				v45 = orr_r(v19, v43);
				v46 = bic_r(v15, v45);
				v47 = any(&v46);
				if v47 {
					v49 = v16.wrapping_add(1u32);
					if v47 {
						v52 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v49 < v52)) {
							(v15, v16, v17, v18, v19) = (v46, v49, v41, v44, v45);
							continue 'l3;
						} else {
							(v27, v28) = (v45, v44);
							break 'b4;
						}
					} else {
						(v27, v28) = (v45, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v45, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, splat(v8 as u32));
			break 'b4;
		}
	}
	v29 = bic_r(v1, v27);
	return bsl_r(v29, splat(4294967295u32 as u32), v28);
}

/// `sk_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ce19d4e19864311(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v100: i64;
	let mut v102: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v117: i64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: u64;
	let mut v120: u32;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v122: u64;
	let mut v131: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v230: bool;
	let mut v139: u32;
	let mut v232: i64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: i64;
	let mut v179: u32;
	let mut v236: u32;
	let mut v158: u64;
	let mut v159: i64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v184: u8;
	let mut v187: u64;
	let mut v238: u64;
	let mut v254: R<1>;
	let mut v255: u32;
	let mut v163: i64;
	let mut v164: i64;
	let mut v195: u32;
	let mut v246: u32;
	let mut v256: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v169: u32;
	let mut v273: bool;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v172: u64;
	let mut v173: u64;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v309: R<1>;
	let mut v296: u32;
	let mut v281: i64;
	let mut v312: bool;
	let mut v287: bool;
	let mut v315: i64;
	let mut v290: i64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v322: u64;
	let mut v323: u8;
	let mut v326: u64;
	let mut v334: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		v37 = a1;
		v38 = i9adbae628bffef8b(cx, fp.wrapping_add(4096), v11, 0u64, 0u32, v37);
		v40 = v38;
		v42 = lo::<1, 2>(shr64(v40, (56u64 as u32) % 64));
		v44 = orr_r(shl64(v40, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v46, v47, v48) = (v11, v44, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v49 = any(&v46);
				if v49 {
					v64 = eq64(and_r(v47, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v65 = and_r(v46, v64);
					v66 = any(&v65);
					if v66 {
						v70 = bsl_w(v65, shl64(v47, (1u64 as u32) % 64), v47);
						v72 = bsl_r(v65, add_r(v48, splat(1u32 as u32)), v48);
						(v46, v47, v48) = (v65, v70, v72);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b11: {
				v51 = add_r(v48, splat(1u32 as u32));
				v52 = a0.wrapping_add(80u64);
				v54 = add64(splat64(v52 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
				v55 = ld_u8((0u64.wrapping_add((v52 as u64))) as *const u8, ix_on(v11, v42), 1);
				v58 = cgt_r(v51, v55);
				v59 = and_r(v11, v58);
				v60 = any(&v59);
				if v60 {
					{ let i = words1(v42); stj_u8(v59, and_r(v51, splat(0xff)), |j| ((0u64.wrapping_add((v52 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b11;
				} else {
					break 'b11;
				}
			}
			'b14: {
				v79 = a0.wrapping_add(8u64);
				v80 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v80 == 3u64)) {
					v83 = a0.wrapping_add(51536u64);
					v84 = mul_r(v42, splat(32u32 as u32));
					v86 = clt_r(v51, splat(32u32 as u32));
					v87 = bic_r(v11, v86);
					v90 = sub_r(add_r(v84, bsl_r(v87, splat(32u32 as u32), v51)), splat(1u32 as u32));
					v93 = add64(splat64(v83 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v94 = (a2 as u32);
					v95 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v83 as u64))) as *const u32, v90.0[r], v11.0[r])));
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (add_r(v95, splat(v94 as u32)), v90, v11); for r in 0..1 { scatter_u32((0u64.wrapping_add((v83 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b14;
				} else {
					break 'b14;
				}
			}
			v100 = (a2 as i64);
			ib0838f09b007fef6(cx, fp.wrapping_add(3072), v11, a0, v38, v100);
			v102 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v102.wrapping_add(a2));
			v105 = (((v79 as u64)) as *const u64).read_unaligned();
			if ((v105 == 2u64)) {
				v108 = i51776a39de0fbc8a(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
				v109 = v108;
				v110 = and_r(v11, v109);
				v111 = bic_r(v11, v110);
				v112 = any(&v111);
				if v112 {
					'b28: {
						v117 = (a0 as i64);
						if v112 {
							v120 = 0u32;
							'l27: loop {
								v122 = ((v117 as u64)).wrapping_add(51536u64);
								(((v122.wrapping_add((((v120 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v112 {
									v131 = v120.wrapping_add(1u32);
									if v112 {
										if ((v131 < 8192u32)) {
											v120 = v131;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					'b42: {
						if v112 {
							v150 = a0.wrapping_add(48u64);
							v151 = (((v150 as u64)) as *const u64).read_unaligned();
							if ((0u64 < v151)) {
								v139 = 0u32;
								'l47: loop {
									'b62: {
										v140 = a0.wrapping_add(18768u64);
										v143 = v140.wrapping_add((((v139 as u64)).wrapping_mul(16u64)));
										v144 = v143.wrapping_add(0u64);
										v145 = (((v144 as u64)) as *const i64).read_unaligned();
										if ((v145 != (-1i64 as i64))) {
											v158 = v143.wrapping_add(8u64);
											v159 = (((v158 as u64)) as *const i64).read_unaligned();
											if ((v159 > (0i64 as i64))) {
												v163 = (((v144 as u64)) as *const i64).read_unaligned();
												v164 = (((v158 as u64)) as *const i64).read_unaligned();
												ie0afb627f07abd9b(cx, fp.wrapping_add(3072), v111, a0, v163, ((v164 as u64)));
												break 'b62;
											} else {
												break 'b62;
											}
										} else {
											break 'b62;
										}
									}
									if v112 {
										v169 = v139.wrapping_add(1u32);
										if v112 {
											v172 = (v169 as u64);
											v173 = (((v150 as u64)) as *const u64).read_unaligned();
											if ((v172 < v173)) {
												v139 = v169;
												continue 'l47;
											} else {
												break 'b42;
											}
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
					'b56: {
						id62e38058abc7e2e(cx, fp.wrapping_add(3072), v111, a0, a1, a2);
						if v112 {
							v179 = 0u32;
							'l55: loop {
								v180 = (v117 as u64);
								v181 = v180.wrapping_add(80u64);
								v183 = v181.wrapping_add(((v179 as u64)));
								v184 = i674b0cbf98a31d8b(cx, fp.wrapping_add(4096), v111, v180, v179);
								(((v183 as u64)) as *mut u8).write_unaligned(v184);
								if v112 {
									v195 = v179.wrapping_add(1u32);
									if v112 {
										if ((v195 < 256u32)) {
											v179 = v195;
											continue 'l55;
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
						} else {
							break 'b56;
						}
					}
					v187 = (v117 as u64);
					(((v187.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
					(((v187.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
					return ;
				} else {
					return ;
				}
			} else {
				v114 = (((v79 as u64)) as *const u64).read_unaligned();
				if ((v114 == 1u64)) {
					v203 = i01e7495f626ac4a3(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
					v204 = v203;
					v205 = and_r(v11, v204);
					v206 = bic_r(v11, v205);
					v207 = any(&v206);
					if v207 {
						'b37: {
							v212 = ge64s(a1, splat64((0i64 as i64) as u64));
							v214 = and_r(v212, lt64(v37, splat64(4294967296u64 as u64)));
							v215 = v214;
							v216 = and_r(v206, v215);
							v218 = (((base_on(&v216, (a0.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
							v221 = and_r(v214, splat(if ((v218 < 1024u64)) { u32::MAX } else { 0 }));
							v222 = and_r(v206, v221);
							v223 = bic_r(v206, v221);
							v224 = any(&v222);
							if v224 {
								ia55b6633c41b03d4(cx, fp.wrapping_add(3072), v222, a0);
								break 'b37;
							} else {
								break 'b37;
							}
						}
						'b52: {
							v230 = any(&v223);
							if v230 {
								v232 = (a0 as i64);
								if v230 {
									v236 = 0u32;
									'l57: loop {
										v238 = ((v232 as u64)).wrapping_add(51536u64);
										(((v238.wrapping_add((((v236 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v230 {
											v246 = v236.wrapping_add(1u32);
											if v230 {
												if ((v246 < 8192u32)) {
													v236 = v246;
													continue 'l57;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
								} else {
									break 'b52;
								}
							} else {
								break 'b52;
							}
						}
						'b68: {
							if v207 {
								(v254, v255) = (v206, 0u32);
								'l67: loop {
									'b85: {
										v256 = a0.wrapping_add(2384u64);
										v260 = (((base_on(&v254, (v256.wrapping_add((((v255 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v261 = (v260 as u64);
										if ((v261 == 0u64)) {
											break 'b85;
										} else {
											v273 = any(&v254);
											if v273 {
												'b99: {
													v275 = and_r(v254, v221);
													v276 = bic_r(v254, v221);
													v277 = any(&v275);
													if v277 {
														v281 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
														ie9702f4178e61770(cx, fp.wrapping_add(3072), v275, a0, v281.wrapping_add(((v255 as i64))), v261);
														break 'b99;
													} else {
														break 'b99;
													}
												}
												v287 = any(&v276);
												if v287 {
													v290 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
													ie0afb627f07abd9b(cx, fp.wrapping_add(3072), v276, a0, v290.wrapping_add(((v255 as i64))), v261);
													break 'b85;
												} else {
													break 'b85;
												}
											} else {
												break 'b85;
											}
										}
									}
									v269 = bic_r(v254, v205);
									v270 = any(&v269);
									if v270 {
										v296 = v255.wrapping_add(1u32);
										if v270 {
											if ((v296 < 4096u32)) {
												(v254, v255) = (v269, v296);
												continue 'l67;
											} else {
												break 'b68;
											}
										} else {
											break 'b68;
										}
									} else {
										break 'b68;
									}
								}
							} else {
								break 'b68;
							}
						}
						v264 = bic_r(v206, v205);
						v265 = any(&v264);
						if v265 {
							'b96: {
								v304 = and_r(v264, v221);
								v305 = bic_r(v264, v221);
								v306 = any(&v304);
								if v306 {
									v309 = i51776a39de0fbc8a(cx, fp.wrapping_add(3072), v304, a0, a1, a2);
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v312 = any(&v305);
							if v312 {
								'b109: {
									id62e38058abc7e2e(cx, fp.wrapping_add(3072), v305, a0, a1, a2);
									v315 = (a0 as i64);
									if v312 {
										v318 = 0u32;
										'l108: loop {
											v319 = (v315 as u64);
											v320 = v319.wrapping_add(80u64);
											v322 = v320.wrapping_add(((v318 as u64)));
											v323 = i674b0cbf98a31d8b(cx, fp.wrapping_add(4096), v305, v319, v318);
											(((v322 as u64)) as *mut u8).write_unaligned(v323);
											if v312 {
												v334 = v318.wrapping_add(1u32);
												if v312 {
													if ((v334 < 256u32)) {
														v318 = v334;
														continue 'l108;
													} else {
														break 'b109;
													}
												} else {
													break 'b109;
												}
											} else {
												break 'b109;
											}
										}
									} else {
										break 'b109;
									}
								}
								v326 = (v315 as u64);
								(((v326.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
								(((v326.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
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
					v209 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((v209 == 0u64)) {
						v342 = i495b9d830f5acc4e(cx, fp.wrapping_add(3072), v11, a0, a1, v100);
						v344 = ceq_r(v342, R([vdupq_n_u32(0); 1]));
						v345 = and_r(v11, v344);
						v346 = any(&v345);
						if v346 {
							i4488f42856b51c82(cx, fp.wrapping_add(3072), v345, a0, a1, a2);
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
	}
}

