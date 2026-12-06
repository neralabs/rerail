//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `po_close`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib1c38405d01c7e3a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u64, a4: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v182: R<4>;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v10: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v194: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v177: u32;
	let mut v103: R<4>;
	let mut v197: u64;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v169: R<4>;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v175: R<2>;
	v4 = k;
	v182 = fla((fp as u64).wrapping_add(0), 4);
	v183 = (fp as u64).wrapping_add(0);
	v184 = a2.wrapping_sub(v183);
	v185 = add64(v182, splat64(v184 as u64));
	v186 = fla((fp as u64).wrapping_add(0), 4);
	v187 = (fp as u64).wrapping_add(0);
	v188 = a3.wrapping_sub(v187);
	v189 = add64(v186, splat64(v188 as u64));
	v190 = fla((fp as u64).wrapping_add(0), 4);
	v191 = (fp as u64).wrapping_add(0);
	v192 = a4.wrapping_sub(v191);
	v193 = add64(v190, splat64(v192 as u64));
	v10 = R([vdupq_n_u32(0); 2]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									v72 = fla((fp as u64).wrapping_add(12288), 4);
									v194 = (fp as u64).wrapping_add(12288);
									v73 = i5b0bf1da3e668983(cx, fp.wrapping_add(16384), v67, a0, a1, splat(v29 as u32), v71, v194);
									v74 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r))));
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										v90 = i65c60c7ffb436fc2(cx, fp.wrapping_add(16384), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 2])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									'b22: {
										v103 = fla((fp as u64).wrapping_add(12544), 4);
										v197 = (fp as u64).wrapping_add(12544);
										v104 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										v105 = fla((fp as u64).wrapping_add(14080), 4);
										v106 = (l64(a0)[first(&v100) & 7] as u64);
										v108 = eq64(a0, splat64(v106 as u64));
										v109 = bic_r(v100, v108);
										v110 = (l64(a1)[first(&v100) & 7] as u64);
										v112 = eq64(a1, splat64(v110 as u64));
										v113 = bic_r(v100, v112);
										v114 = orr_r(v109, v113);
										v115 = any(&v114);
										if v115 {
											i7e1a5bbcec1e50de(cx, fp.wrapping_add(16384), v100, a0, a1, splat(v29 as u32), v104);
											v119 = fla((fp as u64).wrapping_add(34304), 4);
											cpyw((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(34304), &v100, 48);
											break 'b22;
										} else {
											i33cbe66c47a13ed6(cx, fp.wrapping_add(16384), v100, v106, v110, v29, v104);
											v123 = fla((fp as u64).wrapping_add(34304), 4);
											cpyw((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(34304), &v100, 48);
											break 'b22;
										}
									}
									cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(14080), &v100, 48);
									v128 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
									v130 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r))));
									v131 = bsl_w(v100, v128, v31);
									v132 = bsl_r(v100, v130, v32);
									v134 = ceq_r(v132, splat(0u32 as u32));
									v135 = and_r(v100, v134);
									v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v33);
									v137 = orr_r(v30, v135);
									v138 = bic_r(v100, v98);
									v139 = bic_r(v138, v137);
									v140 = any(&v139);
									if v140 {
										'b27: {
											v142 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
											v143 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
											v144 = iffe66e4935a8e304(cx, fp.wrapping_add(16384), v139, v197, v142, v143);
											{ let v: R<4> = v144; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v139, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v139, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v146 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
											v147 = ge64(splat64(4294967295u64 as u64), v146);
											v150 = and_r(v147, ge64(splat64(4294967295u64 as u64), v131));
											v151 = and_r(v139, v150);
											v153 = shr64(mul64(v146, v131), (16u64 as u32) % 64);
											v154 = bic_r(v139, v98);
											v155 = bic_r(v154, v151);
											v156 = any(&v155);
											if v156 {
												v160 = ge64(v146, v131);
												v161 = bic_r(v155, v160);
												v162 = bsl_w(v161, v131, v146);
												v163 = bsl_w(v161, v146, v131);
												v165 = ida1944dd57e9d62b(cx, fp.wrapping_add(17920), v155, shr64(v162, (16u64 as u32) % 64), v163);
												v166 = bsl_w(v155, v165, v153);
												v169 = v166;
												break 'b27;
											} else {
												v169 = v153;
												break 'b27;
											}
										}
										{ let v: R<4> = v169; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v139, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v139, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v171 = 1u64.wrapping_shl(v60 as u32);
										v172 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										{ let v: R<4> = orr_r(v172, splat64(v171 as u64)); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v139, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v139, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v175 = bsl_r(v139, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v175);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v177 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v177, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `delta_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib1d32e6cdf313589(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v14);
			'l3: loop {
				'b7: {
					v21 = if4d177b29973b08b(cx, fp.wrapping_add(7168), v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = ie2f227ac5a57882d(cx, fp.wrapping_add(7168), v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v19, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v19, v68, v55, v20);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v19, 4294967295u32, v55, v20);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v45, v48);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v10, 0u32, v14);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `rr_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib1d5bd025e17227a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i28ff15ad8fc19f1a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i28ff15ad8fc19f1a(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `wv_fits`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib20386830b34af01(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v39: R<2>;
	let mut v45: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v71: R<4>;
	let mut v75: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v25 = and_r(v24, splat(255u32 as u32));
		v29 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v30 = i9563c536bf91777f(cx, fp.wrapping_add(3584), v2, a1, v25, a6);
		v32 = ceq_r(v30, R([vdupq_n_u32(0); 2]));
		v33 = and_r(v2, v32);
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44) = (v34, 0u32, splat(if false { u32::MAX } else { 0 }), v33);
			'l3: loop {
				'b9: {
					v45 = any(&v41);
					if v45 {
						v53 = clt_r(splat(v42 as u32), v29);
						v54 = and_r(v41, v53);
						v55 = any(&v54);
						if v55 {
							'b12: {
								v61 = add_r(a5, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v42))) as u32));
								v63 = add64(a0, cat_w(v61, R([vdupq_n_u32(0); 2])));
								v64 = lda_u32(v63, v54);
								v66 = ceq_r(v64, splat(3u32 as u32));
								v67 = and_r(v54, v66);
								v68 = any(&v67);
								if v68 {
									v71 = id2998a911d6e95d6(cx, fp.wrapping_add(3584), v67, a0, a1, a2, v25, a6, splat(v42 as u32));
									v75 = lda_u32(add64(a0, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v67);
									v78 = id2998a911d6e95d6(cx, fp.wrapping_add(3584), v67, a0, a1, a2, v25, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v75.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v80 = ne64(v71, v78);
									v81 = and_r(v67, v80);
									v82 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v43);
									v83 = orr_r(v44, v81);
									v84 = bic_r(v67, v83);
									(v87, v88, v89) = (v84, v83, v82);
									break 'b12;
								} else {
									(v87, v88, v89) = (v10, v44, v43);
									break 'b12;
								}
							}
							'b17: {
								v90 = bic_r(v54, v87);
								v91 = bic_r(v90, v88);
								v92 = any(&v91);
								if v92 {
									'b18: {
										v94 = lda_u32(v63, v91);
										v95 = ceq_r(v94, splat(2u32 as u32));
										v97 = orr_r(v95, ceq_r(v94, splat(4u32 as u32)));
										v99 = orr_r(v97, ceq_r(v94, splat(5u32 as u32)));
										v100 = v99;
										v101 = and_r(v91, v100);
										v102 = any(&v101);
										if v102 {
											v110 = id2998a911d6e95d6(cx, fp.wrapping_add(3584), v101, a0, a1, a2, v25, a6, splat(v42 as u32));
											v111 = i3c912d03724adfb2(cx, fp.wrapping_add(3584), v101, a0, a1, a2, a3, a4, v61);
											v113 = bsl_r(v101, ne64(v110, v111), v99);
											v116 = v113;
											break 'b18;
										} else {
											v116 = v99;
											break 'b18;
										}
									}
									v117 = v116;
									v118 = and_r(v91, v117);
									v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v89);
									v120 = orr_r(v88, v118);
									(v105, v106) = (v120, v119);
									break 'b17;
								} else {
									(v105, v106) = (v88, v89);
									break 'b17;
								}
							}
							v107 = bic_r(v54, v105);
							v108 = any(&v107);
							if v108 {
								v122 = v42.wrapping_add(1u32);
								(v41, v42, v43, v44) = (v107, v122, v106, v105);
								continue 'l3;
							} else {
								(v47, v48) = (v105, v106);
								break 'b9;
							}
						} else {
							(v47, v48) = (v44, v43);
							break 'b9;
						}
					} else {
						(v47, v48) = (v44, v43);
						break 'b9;
					}
				}
				v49 = bic_r(v34, v47);
				v50 = bsl_r(v49, splat(if true { u32::MAX } else { 0 }), v48);
				v39 = v50;
				break 'b4;
			}
		} else {
			v39 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v39;
}

/// `po_joins`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib21be7b09a19a695(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v8: R<4>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = i3aa3e31222d2bfa3(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib240f197ed9de6d0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i39ec47dcab964081(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib243203e750f4509(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v12: R<2>;
	let mut v35: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: bool;
	let mut v76: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v163: bool;
	let mut v117: u64;
	let mut v125: u64;
	let mut v128: u64;
	let mut v167: u32;
	let mut v171: bool;
	let mut v174: u32;
	let mut v133: u32;
	let mut v135: u64;
	let mut v137: u64;
	let mut v146: i64;
	let mut v159: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v189: bool;
	let mut v192: bool;
	let mut v195: u8;
	let mut v196: u32;
	let mut v198: u64;
	let mut v202: bool;
	let mut v205: bool;
	let mut v181: u32;
	let mut v185: u32;
	let mut v182: u32;
	let mut v183: bool;
	let mut v186: u32;
	let mut v209: u32;
	let mut v210: bool;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v213: bool;
	let mut v216: bool;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v246: u32;
	let mut v220: u8;
	let mut v221: u32;
	let mut v223: u64;
	let mut v229: bool;
	let mut v232: bool;
	let mut v265: u64;
	let mut v267: u64;
	let mut v268: bool;
	let mut v303: u32;
	let mut v299: u64;
	let mut v301: u32;
	let mut v257: u64;
	let mut v261: u64;
	let mut v470: u32;
	let mut v270: u64;
	let mut v271: i64;
	let mut v272: u64;
	let mut v274: u64;
	let mut v278: u64;
	let mut v280: i64;
	let mut v286: u32;
	let mut v288: u64;
	let mut v289: u32;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v306: u32;
	let mut v307: R<2>;
	let mut v463: u32;
	let mut v464: u32;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: u32;
	let mut v313: bool;
	let mut v466: u32;
	let mut v467: i32;
	let mut v441: u32;
	let mut v317: bool;
	let mut v319: bool;
	let mut v481: u32;
	let mut v484: u32;
	let mut v485: u32;
	let mut v444: bool;
	let mut v326: u32;
	let mut v327: bool;
	let mut v330: bool;
	let mut v333: u32;
	let mut v334: bool;
	let mut v337: bool;
	let mut v447: u32;
	let mut v449: bool;
	let mut v452: bool;
	let mut v331: i32;
	let mut v321: i32;
	let mut v338: i32;
	let mut v322: bool;
	let mut v323: u32;
	let mut v324: bool;
	let mut v364: bool;
	let mut v340: u32;
	let mut v358: bool;
	let mut v341: u64;
	let mut v345: u16;
	let mut v346: u32;
	let mut v348: u64;
	let mut v354: bool;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v359: R<2>;
	let mut v368: u32;
	let mut v385: R<2>;
	let mut v383: bool;
	let mut v371: u32;
	let mut v372: bool;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v375: bool;
	let mut v378: bool;
	let mut v433: u32;
	let mut v393: R<2>;
	let mut v418: u32;
	let mut v404: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v405: u64;
	let mut v412: u32;
	let mut v416: R<2>;
	let mut v400: i64;
	let mut v402: u64;
	let mut v424: u32;
	let mut v427: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v52 = (fp as u64).wrapping_add(512);
	v53 = (fp as u64).wrapping_add(3072);
	i841100fc9a10d192(cx, fp.wrapping_add(8704), v12, a0, a1);
	v55 = (fp as u64).wrapping_add(17408);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 80);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 80);
	v59 = (((v53.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v61 = (((v53.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v63 = (((v53.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v65 = (((v53.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v67 = (((v53.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v69 = (((v53.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v71 = (((v53.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v73 = (((v53.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v75 = ((((v53.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v76 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v76 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v71);
	v82 = a0.wrapping_add(328u64);
	(((v82 as u64)) as *mut u32).write_unaligned(v67);
	v84 = a0.wrapping_add(332u64);
	(((v84 as u64)) as *mut u32).write_unaligned(v69);
	v86 = a0.wrapping_add(320u64);
	(((v86 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v69 == v67)) {
		return ;
	} else {
		'b7: {
			v91 = a0.wrapping_add(304u64);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			if ((v92 == 0u32)) {
				v96 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
				if ((v96 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v75 {
			v103 = (((v91 as u64)) as *const u32).read_unaligned();
			if ((v103 == 0u32)) {
				return ;
			} else {
				'b19: {
					v110 = a0.wrapping_add(280u64);
					v111 = (((v110 as u64)) as *const u64).read_unaligned();
					if ((((((v111.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v117 = (((v110 as u64)) as *const u64).read_unaligned();
						v125 = (((v59.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v117.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v128 = v125;
						break 'b19;
					} else {
						v128 = 0u64;
						break 'b19;
					}
				}
				if ((v128 == 0u64)) {
					return ;
				} else {
					v133 = (((v59.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v86 as u64)) as *mut u32).write_unaligned(3u32);
					v135 = a0.wrapping_add(344u64);
					v137 = (((v128 as u64)) as u64);
					(((v135 as u64)) as *mut u64).write_unaligned(v137.wrapping_add(4u64.wrapping_mul((((v133 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v146 = ia48e139383c72acc(cx, fp.wrapping_add(8704), v12, a0, 0u32);
					v159 = (((v59.wrapping_add(((v128.wrapping_add(((4u32.wrapping_mul(((((((((((((v146 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v133))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v82 as u64)) as *mut u32).write_unaligned(v159);
					(((v84 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			}
		} else {
			'b18: {
				v106 = (((v91 as u64)) as *const u32).read_unaligned();
				if ((v106 != 0u32)) {
					v163 = i984f4796ed140adc(cx, fp.wrapping_add(8704), v12, a0, a1);
					if ((!v163)) {
						v167 = (((v82 as u64)) as *const u32).read_unaligned();
						(((v84 as u64)) as *mut u32).write_unaligned(v167);
						return ;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v171 = i99020892425e9b1c(cx, fp.wrapping_add(8704), v12, a0, v52);
			if v171 {
				return ;
			} else {
				v174 = (((v91 as u64)) as *const u32).read_unaligned();
				if ((v174 == 0u32)) {
					return ;
				} else {
					'b28: {
						v178 = (((v91 as u64)) as *const u32).read_unaligned();
						v179 = (0u32 < v178);
						if v179 {
							v189 = (0u32 < v73);
							v192 = v189;
							break 'b28;
						} else {
							v192 = v179;
							break 'b28;
						}
					}
					'b31: {
						if v192 {
							v195 = (((v61.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v196 = (v195 as u32);
							v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v202 = (v196 == ((((v198.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v205 = v202;
							break 'b31;
						} else {
							v205 = v192;
							break 'b31;
						}
					}
					'b35: {
						if v205 {
							v181 = 0u32;
							'l34: loop {
								v182 = v181.wrapping_add(1u32);
								v183 = any(&v12);
								if v183 {
									'b44: {
										v209 = (((v91 as u64)) as *const u32).read_unaligned();
										v210 = (v182 < v209);
										if v210 {
											v213 = (v182 < v73);
											v216 = v213;
											break 'b44;
										} else {
											v216 = v210;
											break 'b44;
										}
									}
									'b56: {
										if v216 {
											v220 = (((v61.wrapping_add(((v182 as u64))) as u64)) as *const u8).read_unaligned();
											v221 = (v220 as u32);
											v223 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v229 = (v221 == ((((v223.wrapping_shr(((4u32.wrapping_mul(v182) as u64)) as u32) as u32)) & 15u32)));
											v232 = v229;
											break 'b56;
										} else {
											v232 = v216;
											break 'b56;
										}
									}
									if v232 {
										v181 = v182;
										continue 'l34;
									} else {
										v185 = v182;
										break 'b35;
									}
								} else {
									v185 = v182;
									break 'b35;
								}
							}
						} else {
							v185 = 0u32;
							break 'b35;
						}
					}
					'b43: {
						v186 = (((v91 as u64)) as *const u32).read_unaligned();
						if ((v185 < v186)) {
							(v236, v237) = (0u32, v35);
							'l42: loop {
								'b77: {
									'b53: {
										if ((v236 == 1u32)) {
											v246 = (((v91 as u64)) as *const u32).read_unaligned();
											if ((v246 == 1u32)) {
												if ((v63 != 0u64)) {
													if ((v65 != 2u32)) {
														v257 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v261 = i11c2925552d746c7(cx, fp.wrapping_add(8704), v12, v63, ((((v257.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v261 != 0u64)) {
															v270 = (fp as u64).wrapping_add(6400);
															v271 = ia48e139383c72acc(cx, fp.wrapping_add(8704), v12, a0, 0u32);
															v272 = (fp as u64).wrapping_add(6656);
															i29e337c96b79b2f0(cx, fp.wrapping_add(8704), v12, v261, v271);
															v274 = (fp as u64).wrapping_add(10240);
															core::ptr::copy((v274 as u64) as *const u8, (v272 as u64) as *mut u8, 8);
															core::ptr::copy((v272 as u64) as *const u8, (v270 as u64) as *mut u8, 8);
															(((v86 as u64)) as *mut u32).write_unaligned(5u32);
															v278 = a0.wrapping_add(340u64);
															v280 = (v261.wrapping_add(136u64) as i64);
															(((v278 as u64)) as *mut u32).write_unaligned(((v280.wrapping_sub(((v63 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v286 = (((v270 as u64)) as *const u32).read_unaligned();
															(((v82 as u64)) as *mut u32).write_unaligned(v286);
															v288 = (fp as u64).wrapping_add(6404);
															v289 = (((v288 as u64)) as *const u32).read_unaligned();
															(((v84 as u64)) as *mut u32).write_unaligned(v289);
															v291 = orr_r(v237, v12);
															v294 = v291;
															break 'b77;
														} else {
															break 'b53;
														}
													} else {
														break 'b53;
													}
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									'b67: {
										v265 = (fp as u64).wrapping_add(8704);
										core::ptr::copy((v52 as u64) as *const u8, (v265 as u64) as *mut u8, 80);
										v267 = (fp as u64).wrapping_add(8768);
										v268 = ((((v267 as u64)) as *const u8).read_unaligned() != 0);
										if v268 {
											v303 = 0u32;
											break 'b67;
										} else {
											v299 = (((v265 as u64)) as *const u64).read_unaligned();
											v301 = (((v299.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v303 = v301;
											break 'b67;
										}
									}
									if ((0u32 < v303)) {
										(v306, v307) = (0u32, v237);
										'l78: loop {
											'b100: {
												v308 = ia9a44d6e349543dd(cx, fp.wrapping_add(8704), v12, v52, v306);
												v310 = (((v308.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v312 = (((v308.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v313 = (v236 == 0u32);
												if v313 {
													'b95: {
														v317 = (v312 == 2u32);
														if v317 {
															v326 = (((v91 as u64)) as *const u32).read_unaligned();
															v327 = (v310 >= v326);
															v330 = v327;
															break 'b95;
														} else {
															v330 = v317;
															break 'b95;
														}
													}
													v331 = (v330 as i32);
													v321 = v331;
													break 'b100;
												} else {
													'b96: {
														v319 = (v312 == 0u32);
														if v319 {
															v333 = (((v91 as u64)) as *const u32).read_unaligned();
															v334 = (v310 == v333);
															v337 = v334;
															break 'b96;
														} else {
															v337 = v319;
															break 'b96;
														}
													}
													v338 = (v337 as i32);
													v321 = v338;
													break 'b100;
												}
											}
											'b107: {
												v322 = (v321 != 0);
												v323 = (((v91 as u64)) as *const u32).read_unaligned();
												v324 = (0u32 < v323);
												if v324 {
													v364 = v322;
													break 'b107;
												} else {
													v364 = v324;
													break 'b107;
												}
											}
											'b111: {
												if v364 {
													v340 = 0u32;
													'l110: loop {
														v341 = v308.wrapping_add(8u64);
														v345 = (((v341.wrapping_add(((2u32.wrapping_mul(v340) as u64))) as u64)) as *const u16).read_unaligned();
														v346 = (v345 as u32);
														v348 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v354 = (v346 == ((((v348.wrapping_shr(((4u32.wrapping_mul(v340) as u64)) as u32) as u32)) & 15u32)));
														v355 = bic_r(v12, v307);
														v356 = any(&v355);
														if v356 {
															v368 = v340.wrapping_add(1u32);
															if v356 {
																'b127: {
																	v371 = (((v91 as u64)) as *const u32).read_unaligned();
																	v372 = (v368 < v371);
																	if v372 {
																		v375 = if any(&v355) { v354 } else { v372 };
																		v378 = v375;
																		break 'b127;
																	} else {
																		v378 = v372;
																		break 'b127;
																	}
																}
																if v378 {
																	v340 = v368;
																	continue 'l110;
																} else {
																	v358 = v354;
																	break 'b111;
																}
															} else {
																v358 = v354;
																break 'b111;
															}
														} else {
															v358 = v354;
															break 'b111;
														}
													}
												} else {
													v358 = v322;
													break 'b111;
												}
											}
											'b118: {
												v359 = bic_r(v12, v307);
												if ((!v358)) {
													v385 = v307;
													break 'b118;
												} else {
													v383 = any(&v359);
													if v383 {
														if v313 {
															(((v86 as u64)) as *mut u32).write_unaligned(4u32);
															i3d5c9c23e7164c8b(cx, fp.wrapping_add(8704), v359, a0, v308);
															v393 = orr_r(v307, v359);
															v385 = v393;
															break 'b118;
														} else {
															if v383 {
																'b140: {
																	if v383 {
																		v418 = (((v91 as u64)) as *const u32).read_unaligned();
																		if ((0u32 < v418)) {
																			(v398, v399) = (2611923443488327891u64, 0u32);
																			'l141: loop {
																				v400 = ia48e139383c72acc(cx, fp.wrapping_add(8704), v359, a0, v399);
																				v402 = id83468113ef9772d(cx, fp.wrapping_add(8704), v359, v59, 0u32, v398, ((v400 as u64)));
																				if v383 {
																					v424 = v399.wrapping_add(1u32);
																					if v383 {
																						v427 = (((v91 as u64)) as *const u32).read_unaligned();
																						if ((v424 < v427)) {
																							(v398, v399) = (v402, v424);
																							continue 'l141;
																						} else {
																							v404 = v402;
																							break 'b140;
																						}
																					} else {
																						v404 = v402;
																						break 'b140;
																					}
																				} else {
																					v404 = v402;
																					break 'b140;
																				}
																			}
																		} else {
																			v404 = 2611923443488327891u64;
																			break 'b140;
																		}
																	} else {
																		v404 = 2611923443488327891u64;
																		break 'b140;
																	}
																}
																v405 = i50e831de74e2dee2(cx, fp.wrapping_add(8704), v359, v59, 0u32, v306, v404);
																(((v86 as u64)) as *mut u32).write_unaligned(1u32);
																(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v306);
																(((v82 as u64)) as *mut u32).write_unaligned(((v405.wrapping_shr(32u64 as u32) as u32)));
																v412 = (((v82 as u64)) as *const u32).read_unaligned();
																(((v84 as u64)) as *mut u32).write_unaligned(v412.wrapping_add(((v405 as u32))));
																v416 = orr_r(v307, v359);
																v385 = v416;
																break 'b118;
															} else {
																v385 = v307;
																break 'b118;
															}
														}
													} else {
														v385 = v307;
														break 'b118;
													}
												}
											}
											v386 = bic_r(v12, v385);
											v387 = any(&v386);
											if v387 {
												v433 = v306.wrapping_add(1u32);
												if v387 {
													if ((v433 < v303)) {
														(v306, v307) = (v433, v385);
														continue 'l78;
													} else {
														v294 = v385;
														break 'b77;
													}
												} else {
													v294 = v385;
													break 'b77;
												}
											} else {
												v294 = v385;
												break 'b77;
											}
										}
									} else {
										v294 = v237;
										break 'b77;
									}
								}
								v295 = bic_r(v12, v294);
								v296 = any(&v295);
								if v296 {
									v441 = v236.wrapping_add(1u32);
									if v296 {
										'b99: {
											v444 = (v441 < 2u32);
											if v444 {
												v447 = (((v91 as u64)) as *const u32).read_unaligned();
												v449 = if any(&v295) { ((v185 < v447)) } else { v444 };
												v452 = v449;
												break 'b99;
											} else {
												v452 = v444;
												break 'b99;
											}
										}
										if v452 {
											(v236, v237) = (v441, v294);
											continue 'l42;
										} else {
											v240 = v294;
											break 'b43;
										}
									} else {
										v240 = v294;
										break 'b43;
									}
								} else {
									v240 = v294;
									break 'b43;
								}
							}
						} else {
							v240 = v35;
							break 'b43;
						}
					}
					v241 = bic_r(v12, v240);
					v242 = any(&v241);
					if v242 {
						if ((v185 == 0u32)) {
							return ;
						} else {
							if v242 {
								'b76: {
									if v242 {
										if ((v67 < v69)) {
											(v463, v464) = (v67, v69);
											'l79: loop {
												'b92: {
													v466 = v463.wrapping_add(v464).checked_div(2u32).unwrap_or(0);
													v467 = i6bcecfb04f07675d(cx, fp.wrapping_add(8704), v241, a0, v52, v466, v185);
													if ((v467 < (0i64 as i32))) {
														v481 = v466.wrapping_add(1u32);
														(v484, v485) = (v481, v464);
														break 'b92;
													} else {
														(v484, v485) = (v463, v466);
														break 'b92;
													}
												}
												if v242 {
													if ((v484 < v485)) {
														(v463, v464) = (v484, v485);
														continue 'l79;
													} else {
														v470 = v484;
														break 'b76;
													}
												} else {
													v470 = v484;
													break 'b76;
												}
											}
										} else {
											v470 = v67;
											break 'b76;
										}
									} else {
										v470 = v67;
										break 'b76;
									}
								}
								(((v86 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v185);
								(((v82 as u64)) as *mut u32).write_unaligned(v470);
								return ;
							} else {
								return ;
							}
						}
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `rg_bounds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib246496cbde026ab(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: R<4>, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v13: i64;
	let mut v14: i64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: bool;
	let mut v51: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: bool;
	let mut v89: bool;
	'b5: {
		v1 = k;
		v13 = (9223372036854775808u64 as i64);
		v14 = (9223372036854775807u64 as i64);
		v15 = a1;
		v16 = bic_r(v1, v15);
		v18 = ceq_r(a0, splat(2u32 as u32));
		v19 = bic_r(v16, v18);
		v21 = ceq_r(a0, splat(3u32 as u32));
		v22 = bic_r(v19, v21);
		v24 = ceq_r(a0, splat(4u32 as u32));
		v25 = bic_r(v22, v24);
		v29 = bsl_r(v16, bsl_r(v19, bsl_r(v22, bsl_r(v25, splat(3u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), splat(4u32 as u32)), a0);
		(((a3 as u64)) as *mut i64).write_unaligned(v13);
		(((a4 as u64)) as *mut i64).write_unaligned(v14);
		v33 = ceq_r(v29, splat(2u32 as u32));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v33);
		v36 = any(&v34);
		if v36 {
			'b6: {
				v39 = eq64(a2, splat64(v13 as u64));
				v40 = and_r(v34, v39);
				v41 = bic_r(v34, v39);
				v42 = any(&v40);
				if v42 {
					(((a3 as u64)) as *mut i64).write_unaligned(v14);
					(((a4 as u64)) as *mut i64).write_unaligned(v13);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v51 = any(&v41);
			if v51 {
				(((a4 as u64)) as *mut i64).write_unaligned((l64(sub64(a2, splat64((1i64 as i64) as u64)))[last(&v41)] as i64));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v45 = any(&v35);
	if v45 {
		'b13: {
			v58 = ceq_r(v29, splat(3u32 as u32));
			v59 = and_r(v35, v58);
			v60 = bic_r(v35, v58);
			v61 = any(&v59);
			if v61 {
				(((a4 as u64)) as *mut i64).write_unaligned((l64(a2)[last(&v59)] as i64));
				break 'b13;
			} else {
				break 'b13;
			}
		}
		v67 = any(&v60);
		if v67 {
			'b20: {
				v70 = ceq_r(v29, splat(4u32 as u32));
				v71 = and_r(v60, v70);
				v72 = bic_r(v60, v70);
				v73 = any(&v71);
				if v73 {
					'b21: {
						v77 = eq64(a2, splat64(v14 as u64));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							(((a3 as u64)) as *mut i64).write_unaligned(v14);
							(((a4 as u64)) as *mut i64).write_unaligned(v13);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v89 = any(&v79);
					if v89 {
						(((a3 as u64)) as *mut i64).write_unaligned((l64(add64(a2, splat64((1i64 as i64) as u64)))[last(&v79)] as i64));
						break 'b20;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			v83 = any(&v72);
			if v83 {
				(((a3 as u64)) as *mut i64).write_unaligned((l64(a2)[last(&v72)] as i64));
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
}

/// `ch_is_agg`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib2b08407a349c1cf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v9: R<4>;
	let mut v11: u32;
	v1 = k;
	v8 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v9 = i544d88d7863fb3a1(cx, fp.wrapping_add(8192), v1, a0, v8, a2, 4u32);
	v11 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
	return eq64(v9, splat64(((v11 as i64)) as u64));
}

/// `clif_f16_size`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib2b4b33b35605550(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = i5cbd18879317efb2(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `k0_item`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib3094b9497eac313(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<4>, a5: u64) -> R<2> {
	let mut v14: R<2>;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: R<4>;
	let mut v44: u32;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v48: R<4>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<4>;
	let mut v96: R<4>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v108: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v178: R<2>;
	'b3: {
		v14 = k;
		v180 = fla((fp as u64).wrapping_add(0), 4);
		v181 = (fp as u64).wrapping_add(0);
		v182 = a5.wrapping_sub(v181);
		v183 = add64(v180, splat64(v182 as u64));
		v44 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v45 = i9ff0b010d8d0b0a8(cx, fp.wrapping_add(14336), v14, a0, splat(v44 as u32));
		v46 = (((a2 as u64)) as *const u64).read_unaligned();
		v48 = i9ff0b010d8d0b0a8(cx, fp.wrapping_add(20992), v14, a0, splat(((v46 as u32)) as u32));
		v50 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v51 = i9ff0b010d8d0b0a8(cx, fp.wrapping_add(14336), v14, a0, splat(v50 as u32));
		v53 = lda_u64_o(add64(v48, splat64(328u64 as u64)), v14);
		v54 = lo::<2, 4>(v53);
		v57 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), add_r(v54, splat(1u32 as u32))));
		v61 = add64(v45, cat_w(add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v54)), R([vdupq_n_u32(0); 2])));
		v62 = lda_u32(v61, v14);
		v64 = add_r(v57, mul_r(splat(36u32 as u32), v62));
		v65 = mul_r(splat(2u32 as u32), a3);
		v71 = lda_u32_o(add64(v45, cat_w(add_r(v64, mul_r(splat(4u32 as u32), add_r(v65, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v14);
		{ let v = v71; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v14, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v73 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
		v74 = fla((fp as u64).wrapping_add(7936), 176);
		v75 = (l64(a0)[first(&v14) & 7] as u64);
		v77 = eq64(a0, splat64(v75 as u64));
		v78 = bic_r(v14, v77);
		v79 = (l64(v48)[first(&v14) & 7] as u64);
		v81 = eq64(v48, splat64(v79 as u64));
		v82 = bic_r(v14, v81);
		v83 = orr_r(v78, v82);
		v84 = (l64(v51)[first(&v14) & 7] as u64);
		v86 = eq64(v51, splat64(v84 as u64));
		v87 = bic_r(v14, v86);
		v88 = orr_r(v83, v87);
		v89 = any(&v88);
		if v89 {
			ibdcf38d224586919(cx, fp.wrapping_add(14336), v14, a0, v48, v51, v73);
			v92 = fla((fp as u64).wrapping_add(26624), 176);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(26624), &v14, 176);
			break 'b3;
		} else {
			i49adade051bda6d7(cx, fp.wrapping_add(14336), v14, v75, v79, v84, v73);
			v96 = fla((fp as u64).wrapping_add(26624), 176);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(26624), &v14, 176);
			break 'b3;
		}
	}
	cpy(l64(a4), at((fp as u64).wrapping_add(7936), iota(0), 176), &v14, 176);
	v100 = add64(a4, splat64(176u64 as u64));
	v101 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
	v108 = lda_u64_o(add64(v48, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v101), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v14);
	sta_u64(v100, v14, v108);
	v111 = add64(a4, splat64(184u64 as u64));
	v113 = lda_u32(add64(v45, splat64(388u64 as u64)), v14);
	sta_u64(v111, v14, cat_w(v113, R([vdupq_n_u32(0); 2])));
	v116 = add64(a4, splat64(192u64 as u64));
	v118 = lda_u32(add64(v45, splat64(392u64 as u64)), v14);
	sta_u64(v116, v14, cat_w(v118, R([vdupq_n_u32(0); 2])));
	v121 = add64(a4, splat64(200u64 as u64));
	v123 = lda_u32(add64(v45, splat64(396u64 as u64)), v14);
	sta_u64(v121, v14, cat_w(v123, R([vdupq_n_u32(0); 2])));
	v126 = add64(a4, splat64(208u64 as u64));
	v128 = lda_u32(add64(v45, splat64(412u64 as u64)), v14);
	sta_u64(v126, v14, cat_w(v128, R([vdupq_n_u32(0); 2])));
	v131 = add64(a4, splat64(216u64 as u64));
	v133 = lda_u32(add64(v45, splat64(416u64 as u64)), v14);
	sta_u64(v131, v14, cat_w(v133, R([vdupq_n_u32(0); 2])));
	v136 = add64(a4, splat64(224u64 as u64));
	v138 = lda_u32(add64(v45, splat64(400u64 as u64)), v14);
	sta_u64(v136, v14, cat_w(v138, R([vdupq_n_u32(0); 2])));
	v141 = add64(a4, splat64(232u64 as u64));
	v143 = lda_u32(add64(v45, splat64(404u64 as u64)), v14);
	sta_u64(v141, v14, cat_w(v143, R([vdupq_n_u32(0); 2])));
	v146 = add64(a4, splat64(240u64 as u64));
	v148 = lda_u32(add64(v45, splat64(408u64 as u64)), v14);
	sta_u64(v146, v14, cat_w(v148, R([vdupq_n_u32(0); 2])));
	v151 = add64(a4, splat64(248u64 as u64));
	v153 = lda_u32(add64(v45, splat64(420u64 as u64)), v14);
	sta_u64(v151, v14, cat_w(v153, R([vdupq_n_u32(0); 2])));
	v156 = add64(a4, splat64(256u64 as u64));
	v158 = lda_u32(add64(v45, splat64(424u64 as u64)), v14);
	sta_u64(v156, v14, cat_w(v158, R([vdupq_n_u32(0); 2])));
	sta_u64(add64(a4, splat64(264u64 as u64)), v14, v45);
	sta_u32(add64(a4, splat64(272u64 as u64)), v14, v54);
	sta_u32(add64(a4, splat64(276u64 as u64)), v14, a3);
	v167 = add64(a4, splat64(280u64 as u64));
	v168 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
	sta_u32(v167, v14, v168);
	v170 = lda_u32(v61, v14);
	v172 = add_r(v57, mul_r(splat(36u32 as u32), v170));
	v178 = lda_u32_o(add64(v45, cat_w(add_r(v172, mul_r(splat(4u32 as u32), add_r(v65, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v14);
	return v178;
}

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib38ebbcef1b19873(cx: Cx) {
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ib56fbdbb4de21f5a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_adder`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib421445d26c0911a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v29: u32;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v13 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27, v28) = (v1, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				v29 = if309c8e2ef9f6961(cx, fp.wrapping_add(2048), v25, a0, a1, v26);
				v33 = (((base_on(&v25, (a0.wrapping_add(((v29.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v35 = ceq_r(splat(v33 as u32), a2);
				v36 = and_r(v25, v35);
				v37 = bsl_r(v36, splat(v29 as u32), v27);
				v38 = orr_r(v28, v36);
				v39 = bic_r(v25, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v26.wrapping_add(1u32);
					if v40 {
						if ((v49 <= v22)) {
							(v25, v26, v27, v28) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v5, splat(v9 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat(4294967295u32 as u32), v43);
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib439c4dd5b754cc5(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i94901dd9582692c1(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib481ca2ca5ae3abc(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if3fc11ed6007b7e4(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `i128_max`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib48604e9bb763027(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64) {
	let mut v0: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: R<4>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v41 = fla((fp as u64).wrapping_add(0), 4);
	v42 = (fp as u64).wrapping_add(0);
	v43 = a1.wrapping_sub(v42);
	v44 = add64(v41, splat64(v43 as u64));
	v5 = add64(a0, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(v44, splat64(256u64 as u64));
	v8 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a0, v16);
	v18 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v43 as u64)).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v29 = lda_u64(v5, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((fp as u64).wrapping_add(4096), 16);
	stj_u64(v0, v27, |j| (((fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v30, |j| (((fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(1024), 16);
	cpyb((fp as u64).wrapping_add(1024), (fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((fp as u64).wrapping_add(1536), 16);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib4898c9eeaf7b345(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i5ac9d748b0bf199c(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `names_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib4a4235521f27088(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: u64;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v63: R<4>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v76: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v14 = i44ab4d22d6c7bdd6(cx, fp.wrapping_add(6656), v1, a0, a1);
		v15 = and_r(v14, splat(65535u32 as u32));
		v16 = fla((fp as u64).wrapping_add(768), 56);
		v17 = fla((fp as u64).wrapping_add(6144), 24);
		zrob((fp as u64).wrapping_add(6144), &v1, 24);
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		stj_u64(v1, splat64(v19 as u64), |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(6152), 24);
		v22 = a0.wrapping_add(8u64);
		v23 = (((v22 as u64)) as *const u64).read_unaligned();
		v24 = a0.wrapping_add(40u64);
		v25 = (((v22 as u64)) as *const u64).read_unaligned();
		v26 = i846771c0efbf0562(cx, fp.wrapping_add(8192), v1, v23, v24, v25, a1);
		stj_u32(v1, v26, |j| (((fp as u64).wrapping_add(6152)).wrapping_add(j as u64 * 24)) as *mut u8);
		v28 = fla((fp as u64).wrapping_add(6156), 24);
		v29 = (((v22 as u64)) as *const u64).read_unaligned();
		v30 = (((v22 as u64)) as *const u64).read_unaligned();
		v31 = i1b2c69047e488ddc(cx, fp.wrapping_add(8192), v1, v29, v24, v30, a1);
		stj_u32(v1, v31, |j| (((fp as u64).wrapping_add(6156)).wrapping_add(j as u64 * 24)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(6160), 24);
		stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(6160)).wrapping_add(j as u64 * 24)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(6144), &v1, 24);
		v37 = fla((fp as u64).wrapping_add(2560), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v40 = fla((fp as u64).wrapping_add(817), 56);
		v41 = ceq_r(v15, splat(41u32 as u32));
		stj_u8(v1, and_r(orr_r(v41, ceq_r(v15, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(816), 56);
		v46 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v47 = v46;
		v48 = bic_r(v1, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = cge_r(v15, splat(51u32 as u32));
				v52 = v51;
				v53 = and_r(v48, v52);
				v54 = any(&v53);
				if v54 {
					'b9: {
						v66 = i44ab4d22d6c7bdd6(cx, fp.wrapping_add(7680), v53, a0, a1);
						v69 = ceq_r(cne_r(and_r(v66, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
						v70 = v69;
						v71 = and_r(v53, v70);
						v72 = any(&v71);
						if v72 {
							v78 = (((v22 as u64)) as *const u64).read_unaligned();
							v79 = (((v22 as u64)) as *const u64).read_unaligned();
							v80 = i4cb1fe2ff383ad77(cx, fp.wrapping_add(6656), v71, v78, v24, v79, a1);
							v82 = bsl_r(v71, ceq_r(v80, splat(4294967295u32 as u32)), v69);
							v85 = v82;
							break 'b9;
						} else {
							v85 = v69;
							break 'b9;
						}
					}
					v86 = bsl_r(v53, v85, v51);
					v75 = v86;
					break 'b8;
				} else {
					v75 = v51;
					break 'b8;
				}
			}
			v76 = bsl_r(v48, v75, v46);
			v57 = v76;
			break 'b5;
		} else {
			v57 = v46;
			break 'b5;
		}
	}
	stj_u8(v1, and_r(v57, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v59 = fla((fp as u64).wrapping_add(818), 56);
	v61 = i1db5aa9d53c6bfcd(cx, fp.wrapping_add(5632), v1, splat64(a0 as u64), a1, add64(v16, splat64(24u64 as u64)));
	stj_u8(v1, and_r(v61, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v63 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib4c64a4cfdebffa0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `intern_made_hash_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib502ed0d48885eaa(cx: Cx) {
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	id43382136b2a08a2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ic_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ib50e698e647b39d4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: i64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v98: u32;
	let mut v151: bool;
	let mut v94: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v161: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v215: u64;
	let mut v216: u64;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v122: u64;
	let mut v163: i64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: i64;
	let mut v169: u64;
	let mut v170: i64;
	let mut v174: u64;
	let mut v178: i64;
	let mut v180: i64;
	let mut v181: i64;
	let mut v183: i64;
	let mut v188: u64;
	let mut v241: u64;
	let mut v349: u64;
	let mut v111: bool;
	let mut v124: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v144: i64;
	let mut v146: u64;
	let mut v149: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v196: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v208: u64;
	let mut v210: u64;
	let mut v213: u64;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v249: u64;
	let mut v253: u64;
	let mut v255: u64;
	let mut v256: u64;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v357: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v364: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v372: u64;
	let mut v375: u64;
	let mut v378: u64;
	let mut v275: u64;
	let mut v383: u64;
	let mut v277: u32;
	let mut v279: u32;
	let mut v280: u32;
	let mut v283: u64;
	let mut v287: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v295: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v307: u64;
	let mut v310: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v391: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v398: u64;
	let mut v405: i64;
	let mut v407: u64;
	let mut v410: u64;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: u32;
	let mut v320: u32;
	let mut v323: u64;
	let mut v327: u64;
	let mut v329: u64;
	let mut v330: u64;
	let mut v335: u64;
	let mut v337: i64;
	let mut v339: i64;
	let mut v341: u64;
	let mut v344: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = v36;
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i15cd18e2f38668d2(cx, fp.wrapping_add(4096), v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					'b18: {
						v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						if ((v85.wrapping_sub(0u32) > 1u32)) {
							(v91, v92) = (0u32, v85);
							'l17: loop {
								'b34: {
									v94 = v91.wrapping_add(v92).checked_div(2u32).unwrap_or(0);
									v95 = ic52ef80a04a656dc(cx, fp.wrapping_add(4096), v17, a0, v94);
									if ((v95 <= a1)) {
										(v109, v110) = (v92, v94);
										break 'b34;
									} else {
										(v109, v110) = (v94, v91);
										break 'b34;
									}
								}
								v111 = any(&v17);
								if v111 {
									if ((v109.wrapping_sub(v110) > 1u32)) {
										(v91, v92) = (v110, v109);
										continue 'l17;
									} else {
										v98 = v110;
										break 'b18;
									}
								} else {
									v98 = v110;
									break 'b18;
								}
							}
						} else {
							v98 = 0u32;
							break 'b18;
						}
					}
					'b35: {
						v99 = i15cd18e2f38668d2(cx, fp.wrapping_add(4096), v17, a0);
						v100 = (v98 as u64);
						v101 = (v32 as u64);
						v102 = v100.wrapping_mul(v101);
						if ((v32 == 0u32)) {
							v122 = 0u64;
							break 'b35;
						} else {
							if ((v32 >= 64u32)) {
								v146 = (!0u64);
								v122 = v146;
								break 'b35;
							} else {
								v149 = 1u64.wrapping_shl(v101 as u32).wrapping_sub(1u64);
								v122 = v149;
								break 'b35;
							}
						}
					}
					v124 = (v102.wrapping_shr(6u64 as u32) as u32);
					v126 = (((v102 & 63u64)) as u32);
					v127 = 8u32.wrapping_mul(v124);
					v130 = (((v99.wrapping_add(((v127 as u64))) as u64)) as *const u64).read_unaligned();
					v134 = (((v99.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v136 = v130.wrapping_shr(((v126 as u64)) as u32);
					v137 = v134.wrapping_shl(1u64 as u32);
					v144 = v36.wrapping_add(((((((v136 | v137.wrapping_shl(((63u32.wrapping_sub(v126) as u64)) as u32))) & v122)) as i64)));
					v42 = v144;
					break 'b3;
				} else {
					if ((v30 == 3u32)) {
						'b27: {
							v151 = (v32 == 0u32);
							if v151 {
								v161 = 0u64;
								break 'b27;
							} else {
								'b38: {
									v156 = i15cd18e2f38668d2(cx, fp.wrapping_add(4096), v17, a0);
									v157 = (a1 as u64);
									v158 = (v32 as u64);
									v159 = v157.wrapping_mul(v158);
									if v151 {
										v188 = 0u64;
										break 'b38;
									} else {
										if ((v32 >= 64u32)) {
											v210 = (!0u64);
											v188 = v210;
											break 'b38;
										} else {
											v213 = 1u64.wrapping_shl(v158 as u32).wrapping_sub(1u64);
											v188 = v213;
											break 'b38;
										}
									}
								}
								v190 = (v159.wrapping_shr(6u64 as u32) as u32);
								v192 = (((v159 & 63u64)) as u32);
								v193 = 8u32.wrapping_mul(v190);
								v196 = (((v156.wrapping_add(((v193 as u64))) as u64)) as *const u64).read_unaligned();
								v200 = (((v156.wrapping_add(((v193.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v202 = v196.wrapping_shr(((v192 as u64)) as u32);
								v203 = v200.wrapping_shl(1u64 as u32);
								v208 = (((v202 | v203.wrapping_shl(((63u32.wrapping_sub(v192) as u64)) as u32))) & v188);
								v161 = v208;
								break 'b27;
							}
						}
						v163 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v164 = (v163 as u64);
						v165 = (a1 as u64);
						v166 = (v164 as i64);
						v169 = v165.wrapping_mul(((((v166 as u32)) as u64)));
						v170 = (a1 as i64);
						v174 = ((v170.wrapping_mul(v166.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v178 = v36.wrapping_add(((v174.wrapping_add(v169.wrapping_shr(16u64 as u32)) as i64)));
						v180 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v181 = v178.wrapping_add(v180);
						v183 = v181.wrapping_add(((v161 as i64)));
						v42 = v183;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b41: {
								v215 = id0cbf6dfa67cca4e(cx, fp.wrapping_add(4096), v17, a0);
								v216 = (v215 as u64);
								v217 = a1.wrapping_shr(7u32 as u32);
								v219 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 as u64);
								v221 = (v32 as u64);
								v226 = v220.wrapping_mul(v221).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v227 = (v216 as u64);
								v228 = (v217 as u64);
								v229 = v228.wrapping_mul(v221);
								if ((v32 == 0u32)) {
									v241 = 0u64;
									break 'b41;
								} else {
									if ((v32 >= 64u32)) {
										v267 = (!0u64);
										v241 = v267;
										break 'b41;
									} else {
										v270 = 1u64.wrapping_shl(v221 as u32).wrapping_sub(1u64);
										v241 = v270;
										break 'b41;
									}
								}
							}
							'b55: {
								v243 = (v229.wrapping_shr(6u64 as u32) as u32);
								v245 = (((v229 & 63u64)) as u32);
								v246 = 8u32.wrapping_mul(v243);
								v249 = (((v227.wrapping_add(((v246 as u64))) as u64)) as *const u64).read_unaligned();
								v253 = (((v227.wrapping_add(((v246.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v255 = v249.wrapping_shr(((v245 as u64)) as u32);
								v256 = v253.wrapping_shl(1u64 as u32);
								v261 = (((v255 | v256.wrapping_shl(((63u32.wrapping_sub(v245) as u64)) as u32))) & v241);
								v262 = (v34 as u64);
								v264 = v226.wrapping_add(v228.wrapping_mul(v262));
								if ((v34 == 0u32)) {
									v275 = 0u64;
									break 'b55;
								} else {
									if ((v34 >= 64u32)) {
										v307 = (!0u64);
										v275 = v307;
										break 'b55;
									} else {
										v310 = 1u64.wrapping_shl(v262 as u32).wrapping_sub(1u64);
										v275 = v310;
										break 'b55;
									}
								}
							}
							'b63: {
								v277 = (v264.wrapping_shr(6u64 as u32) as u32);
								v279 = (((v264 & 63u64)) as u32);
								v280 = 8u32.wrapping_mul(v277);
								v283 = (((v227.wrapping_add(((v280 as u64))) as u64)) as *const u64).read_unaligned();
								v287 = (((v227.wrapping_add(((v280.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v289 = v283.wrapping_shr(((v279 as u64)) as u32);
								v290 = v287.wrapping_shl(1u64 as u32);
								v295 = (((v289 | v290.wrapping_shl(((63u32.wrapping_sub(v279) as u64)) as u32))) & v275);
								v297 = (((v295 & 127u64)) as u32);
								v298 = i15cd18e2f38668d2(cx, fp.wrapping_add(4096), v17, a0);
								v299 = v295.wrapping_shr(7u64 as u32);
								v301 = (((a1 & 127u32)) as u64);
								v302 = (v297 as u64);
								v304 = v299.wrapping_add(v301.wrapping_mul(v302));
								if ((v297 == 0u32)) {
									v315 = 0u64;
									break 'b63;
								} else {
									if ((v297 >= 64u32)) {
										v341 = (!0u64);
										v315 = v341;
										break 'b63;
									} else {
										v344 = 1u64.wrapping_shl(v302 as u32).wrapping_sub(1u64);
										v315 = v344;
										break 'b63;
									}
								}
							}
							v317 = (v304.wrapping_shr(6u64 as u32) as u32);
							v319 = (((v304 & 63u64)) as u32);
							v320 = 8u32.wrapping_mul(v317);
							v323 = (((v298.wrapping_add(((v320 as u64))) as u64)) as *const u64).read_unaligned();
							v327 = (((v298.wrapping_add(((v320.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v329 = v323.wrapping_shr(((v319 as u64)) as u32);
							v330 = v327.wrapping_shl(1u64 as u32);
							v335 = (((v329 | v330.wrapping_shl(((63u32.wrapping_sub(v319) as u64)) as u32))) & v315);
							v337 = v36.wrapping_add(((v261 as i64)));
							v339 = v337.wrapping_add(((v335 as i64)));
							v42 = v339;
							break 'b3;
						} else {
							'b44: {
								v232 = i15cd18e2f38668d2(cx, fp.wrapping_add(4096), v17, a0);
								v233 = (a1 as u64);
								v234 = (v34 as u64);
								v235 = v233.wrapping_mul(v234);
								if ((v34 == 0u32)) {
									v349 = 0u64;
									break 'b44;
								} else {
									if ((v34 >= 64u32)) {
										v375 = (!0u64);
										v349 = v375;
										break 'b44;
									} else {
										v378 = 1u64.wrapping_shl(v234 as u32).wrapping_sub(1u64);
										v349 = v378;
										break 'b44;
									}
								}
							}
							'b58: {
								v351 = (v235.wrapping_shr(6u64 as u32) as u32);
								v353 = (((v235 & 63u64)) as u32);
								v354 = 8u32.wrapping_mul(v351);
								v357 = (((v232.wrapping_add(((v354 as u64))) as u64)) as *const u64).read_unaligned();
								v361 = (((v232.wrapping_add(((v354.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v363 = v357.wrapping_shr(((v353 as u64)) as u32);
								v364 = v361.wrapping_shl(1u64 as u32);
								v369 = (((v363 | v364.wrapping_shl(((63u32.wrapping_sub(v353) as u64)) as u32))) & v349);
								v370 = id0cbf6dfa67cca4e(cx, fp.wrapping_add(4096), v17, a0);
								v371 = (v32 as u64);
								v372 = v369.wrapping_mul(v371);
								if ((v32 == 0u32)) {
									v383 = 0u64;
									break 'b58;
								} else {
									if ((v32 >= 64u32)) {
										v407 = (!0u64);
										v383 = v407;
										break 'b58;
									} else {
										v410 = 1u64.wrapping_shl(v371 as u32).wrapping_sub(1u64);
										v383 = v410;
										break 'b58;
									}
								}
							}
							v385 = (v372.wrapping_shr(6u64 as u32) as u32);
							v387 = (((v372 & 63u64)) as u32);
							v388 = 8u32.wrapping_mul(v385);
							v391 = (((v370.wrapping_add(((v388 as u64))) as u64)) as *const u64).read_unaligned();
							v395 = (((v370.wrapping_add(((v388.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v397 = v391.wrapping_shr(((v387 as u64)) as u32);
							v398 = v395.wrapping_shl(1u64 as u32);
							v405 = v36.wrapping_add(((((((v397 | v398.wrapping_shl(((63u32.wrapping_sub(v387) as u64)) as u32))) & v383)) as i64)));
							v42 = v405;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

