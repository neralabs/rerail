//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_close`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f4e684932add7e3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v10: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v194: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v177: u32;
	let mut v103: R<2>;
	let mut v197: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v175: R<1>;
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
	v10 = R([vdupq_n_u32(0); 1]);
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
							v59 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(10240), 4);
									v194 = (fp as u64).wrapping_add(10240);
									v73 = i8ef58cdf926d4e85(cx, fp.wrapping_add(14336), v67, a0, a1, splat(v29 as u32), v71, v194);
									v74 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]);
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v90 = i0b60c56e616b1b86(cx, fp.wrapping_add(14336), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 1])), v75);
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
										v103 = fla((fp as u64).wrapping_add(10496), 4);
										v197 = (fp as u64).wrapping_add(10496);
										v104 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v105 = fla((fp as u64).wrapping_add(12032), 4);
										v106 = (l64(a0)[first(&v100) & 7] as u64);
										v108 = eq64(a0, splat64(v106 as u64));
										v109 = bic_r(v100, v108);
										v110 = (l64(a1)[first(&v100) & 7] as u64);
										v112 = eq64(a1, splat64(v110 as u64));
										v113 = bic_r(v100, v112);
										v114 = orr_r(v109, v113);
										v115 = any(&v114);
										if v115 {
											ib25f0eadbda146a6(cx, fp.wrapping_add(14336), v100, a0, a1, splat(v29 as u32), v104);
											v119 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										} else {
											i0499f9baa2dd8641(cx, fp.wrapping_add(14336), v100, v106, v110, v29, v104);
											v123 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										}
									}
									cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(12032), &v100, 48);
									v128 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v130 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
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
											v142 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v143 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v144 = ie67b99bd9296993d(cx, fp.wrapping_add(14336), v139, v197, v142, v143);
											{ let v: R<2> = v144; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
											v146 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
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
												v165 = ia85e6cf51a4b2785(cx, fp.wrapping_add(15872), v155, shr64(v162, (16u64 as u32) % 64), v163);
												v166 = bsl_w(v155, v165, v153);
												v169 = v166;
												break 'b27;
											} else {
												v169 = v153;
												break 'b27;
											}
										}
										{ let v: R<2> = v169; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
										v171 = 1u64.wrapping_shl(v60 as u32);
										v172 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										{ let v: R<2> = orr_r(v172, splat64(v171 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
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
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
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

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f5f79440767c67c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	v1 = k;
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = i25373c793e61d841(cx, fp.wrapping_add(4608), v1, v10);
	(v15, v16, v17) = (v1, splat(v12 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v26 = clt_r(v16, v17);
				v27 = and_r(v15, v26);
				v28 = any(&v27);
				if v28 {
					v32 = R([{ let r = 0usize; vshlq_u32(add_r(v16, v17).0[r], vdupq_n_s32(-1)) }]);
					v33 = ica071c308dd8474e(cx, fp.wrapping_add(6144), v27, v10, 0u32, v32, splat(0u32 as u32), 0u64);
					v36 = lt64s(v33, a1);
					v37 = and_r(v27, v36);
					v38 = bic_r(v27, v36);
					v40 = bsl_r(v37, add_r(v32, splat(1u32 as u32)), v16);
					v41 = bsl_r(v38, v32, v17);
					(v15, v16, v17) = (v27, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v20 = clt_r(v16, splat(v13 as u32));
			v21 = v20;
			v22 = and_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				v44 = ica071c308dd8474e(cx, fp.wrapping_add(6144), v22, v10, 0u32, v16, splat(0u32 as u32), 0u64);
				v47 = bsl_r(v22, eq64(v44, a1), v20);
				v50 = v47;
				break 'b9;
			} else {
				v50 = v20;
				break 'b9;
			}
		}
		v51 = v50;
		v52 = bic_r(v1, v51);
		return bsl_r(v52, splat(4294967295u32 as u32), v16);
	}
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f9c8741f7e52125(cx: Cx) {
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
	i6d46654d88eb2e65(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fa3ebbe4347f65e(cx: Cx) {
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
	i190ba702c954925e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fcfcffcfb1893be(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: u32, a11: R<2>, a12: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: u64;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u64;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v260: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v261: R<1>;
	let mut v315: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v317: R<1>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v364: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v38 = (l64(a0)[first(&v6) & 7] as u64);
		v40 = eq64(a0, splat64(v38 as u64));
		v41 = bic_r(v6, v40);
		v42 = (l64(a1)[first(&v6) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a2)[first(&v6) & 7] as u64);
		v49 = eq64(a2, splat64(v47 as u64));
		v50 = bic_r(v6, v49);
		v51 = orr_r(v46, v50);
		v52 = (l64(a3)[first(&v6) & 7] as u64);
		v54 = eq64(a3, splat64(v52 as u64));
		v55 = bic_r(v6, v54);
		v56 = orr_r(v51, v55);
		v57 = (l64(a4)[first(&v6) & 7] as u64);
		v59 = eq64(a4, splat64(v57 as u64));
		v60 = bic_r(v6, v59);
		v61 = orr_r(v56, v60);
		v62 = (l64(a5)[first(&v6) & 7] as u64);
		v64 = eq64(a5, splat64(v62 as u64));
		v65 = bic_r(v6, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(a6)[first(&v6) & 7] as u64);
		v69 = eq64(a6, splat64(v67 as u64));
		v70 = bic_r(v6, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a7)[first(&v6) & 7] as u64);
		v74 = eq64(a7, splat64(v72 as u64));
		v75 = bic_r(v6, v74);
		v76 = orr_r(v71, v75);
		v77 = (l64(a11)[first(&v6) & 7] as u64);
		v79 = eq64(a11, splat64(v77 as u64));
		v80 = bic_r(v6, v79);
		v81 = orr_r(v76, v80);
		v82 = any(&v81);
		if v82 {
			'b8: {
				v86 = lda_u32_o(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 1]))), v6);
				v87 = ceq_r(v86, splat(6u32 as u32));
				v90 = orr_r(v87, ceq_r(v86, splat(8u32 as u32)));
				v91 = and_r(v6, v90);
				v92 = any(&v91);
				if v92 {
					v99 = ne64(a11, splat64(0u64 as u64));
					v100 = and_r(v91, v99);
					v101 = any(&v100);
					if v101 {
						ie6df6516aec065d4(cx, fp.wrapping_add(33280), v100, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						(v104, v105) = (v91, 1u32);
						break 'b8;
					} else {
						(v104, v105) = (v91, 1u32);
						break 'b8;
					}
				} else {
					(v104, v105) = (v20, v27);
					break 'b8;
				}
			}
			v106 = bic_r(v6, v104);
			v107 = any(&v106);
			if v107 {
				'b15: {
					v112 = add64(a7, splat64(324u64 as u64));
					v113 = lda_u32(v112, v106);
					v120 = lda_u32_o(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v113, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
					v122 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v106);
					v127 = lda_u32_o(add64(a1, cat_w(add_r(v122, mul_r(splat(4u32 as u32), v120)), R([vdupq_n_u32(0); 1]))), v106);
					v131 = lda_u32_o(add64(a1, cat_w(add_r(v127, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v106);
					v133 = cne_r(v131, splat(0u32 as u32));
					v134 = and_r(v106, v133);
					v135 = any(&v134);
					if v135 {
						'b16: {
							v138 = fla((fp as u64).wrapping_add(41728), 288);
							v139 = (l64(a0)[first(&v134) & 7] as u64);
							v141 = eq64(a0, splat64(v139 as u64));
							v142 = bic_r(v134, v141);
							v143 = (l64(a1)[first(&v134) & 7] as u64);
							v145 = eq64(a1, splat64(v143 as u64));
							v146 = bic_r(v134, v145);
							v147 = orr_r(v142, v146);
							v148 = (l64(a4)[first(&v134) & 7] as u64);
							v150 = eq64(a4, splat64(v148 as u64));
							v151 = bic_r(v134, v150);
							v152 = orr_r(v147, v151);
							v153 = (l64(a7)[first(&v134) & 7] as u64);
							v155 = eq64(a7, splat64(v153 as u64));
							v156 = bic_r(v134, v155);
							v157 = orr_r(v152, v156);
							v158 = (l64(a6)[first(&v134) & 7] as u64);
							v160 = eq64(a6, splat64(v158 as u64));
							v161 = bic_r(v134, v160);
							v162 = orr_r(v157, v161);
							v163 = any(&v162);
							if v163 {
								id8154d3f9160046a(cx, fp.wrapping_add(60416), v134, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
								v172 = fla((fp as u64).wrapping_add(79872), 288);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(79872), &v134, 288);
								break 'b16;
							} else {
								i852177f66d222ca2(cx, fp.wrapping_add(60416), v134, v139, v143, v148, v153, a8, v158, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
								v176 = fla((fp as u64).wrapping_add(79872), 288);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(79872), &v134, 288);
								break 'b16;
							}
						}
						v179 = fla((fp as u64).wrapping_add(51200), 288);
						cpyb((fp as u64).wrapping_add(51200), (fp as u64).wrapping_add(41728), &v134, 288);
						v181 = fla((fp as u64).wrapping_add(10240), 288);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(51200), &v134, 288);
						v183 = iedc78ab395784b8e(cx, fp.wrapping_add(33280), v134, v181, a5, a9, a11, a12);
						v184 = bsl_r(v134, v183, splat(v105 as u32));
						v185 = orr_r(v104, v134);
						(v166, v167) = (v185, v184);
						break 'b15;
					} else {
						(v166, v167) = (v104, splat(v105 as u32));
						break 'b15;
					}
				}
				v168 = bic_r(v106, v166);
				v169 = any(&v168);
				if v169 {
					'b21: {
						v187 = lda_u32(v112, v168);
						v194 = lda_u32_o(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v187, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v168);
						v195 = fla((fp as u64).wrapping_add(19712), 176);
						v197 = lda_u64_o(add64(a6, splat64(24u64 as u64)), v168);
						v198 = fla((fp as u64).wrapping_add(25344), 176);
						v199 = (l64(a0)[first(&v168) & 7] as u64);
						v201 = eq64(a0, splat64(v199 as u64));
						v202 = bic_r(v168, v201);
						v203 = (l64(a2)[first(&v168) & 7] as u64);
						v205 = eq64(a2, splat64(v203 as u64));
						v206 = bic_r(v168, v205);
						v207 = orr_r(v202, v206);
						v208 = (l64(a3)[first(&v168) & 7] as u64);
						v210 = eq64(a3, splat64(v208 as u64));
						v211 = bic_r(v168, v210);
						v212 = orr_r(v207, v211);
						v213 = (l64(v197)[first(&v168) & 7] as u64);
						v215 = eq64(v197, splat64(v213 as u64));
						v216 = bic_r(v168, v215);
						v217 = orr_r(v212, v216);
						v218 = any(&v217);
						if v218 {
							ib966a946512e19ea(cx, fp.wrapping_add(33280), v168, a0, a2, v194, a3, v197);
							v222 = fla((fp as u64).wrapping_add(51200), 176);
							cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						} else {
							i66205a140f26b2ba(cx, fp.wrapping_add(33280), v168, splat64(v199 as u64), splat64(v203 as u64), v194, v208, v213);
							v226 = fla((fp as u64).wrapping_add(51200), 176);
							cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						}
					}
					'b24: {
						cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(25344), &v168, 176);
						v236 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v194), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v168);
						v237 = v236;
						if ((a10 == 1u32)) {
							break 'b24;
						} else {
							if ((a10 == 2u32)) {
								break 'b24;
							} else {
								if v169 {
									'b38: {
										if ((a10 == 3u32)) {
											v298 = if5801015cba64859(cx, fp.wrapping_add(33280), v168, a1, v195, v237, a7, a8, a9);
											v299 = lo::<1, 2>(v298);
											v301 = lo::<1, 2>(shr64(v298, (32u64 as u32) % 64));
											v302 = i1875595e98f43883(cx, fp.wrapping_add(33280), v168, v195, v301, v299);
											(v311, v312, v313, v314) = (v168, v302, splat(if false { u32::MAX } else { 0 }), v20);
											'l37: loop {
												'b50: {
													v315 = any(&v311);
													if v315 {
														v320 = cne_r(v312, splat(4294967295u32 as u32));
														v321 = and_r(v311, v320);
														v322 = any(&v321);
														if v322 {
															v325 = ic40020fa08885719(cx, fp.wrapping_add(33280), v321, a1, v195, v237, a7, a8, a9, v312);
															v326 = v325;
															v327 = and_r(v321, v326);
															v328 = bsl_r(v327, splat(if true { u32::MAX } else { 0 }), v313);
															v329 = orr_r(v314, v327);
															v330 = bic_r(v321, v329);
															v331 = bic_r(v330, v166);
															v332 = any(&v331);
															if v332 {
																v335 = i4e7d7c87dc283d48(cx, fp.wrapping_add(33280), v331, v195, v301, v299, v312);
																(v311, v312, v313, v314) = (v331, v335, v328, v329);
																continue 'l37;
															} else {
																v317 = v328;
																break 'b50;
															}
														} else {
															v317 = v313;
															break 'b50;
														}
													} else {
														v317 = v313;
														break 'b50;
													}
												}
												if v169 {
													v338 = and_r(v317, splat(1));
													v342 = lda_u32_o(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v168);
													v348 = cne_r(v338, and_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v342.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v349 = bic_r(v168, v348);
													v350 = bsl_r(v349, splat(0u32 as u32), splat(1u32 as u32));
													v309 = v350;
													break 'b38;
												} else {
													v309 = splat(0u32 as u32);
													break 'b38;
												}
											}
										} else {
											v304 = i253e27bbb6582400(cx, fp.wrapping_add(33280), v168, a1, v195, v237, a7, a8, a9);
											v305 = v304;
											v306 = bic_r(v168, v305);
											v307 = bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32));
											v309 = v307;
											break 'b38;
										}
									}
									if v169 {
										'b60: {
											v353 = ceq_r(v309, splat(1u32 as u32));
											v356 = and_r(v353, ne64(a11, splat64(0u64 as u64)));
											v357 = and_r(v168, v356);
											v358 = any(&v357);
											if v358 {
												ie6df6516aec065d4(cx, fp.wrapping_add(33280), v357, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
												break 'b60;
											} else {
												break 'b60;
											}
										}
										v364 = bsl_r(v168, v309, v167);
										v96 = v364;
										break 'b5;
									} else {
										v96 = v167;
										break 'b5;
									}
								} else {
									v96 = v167;
									break 'b5;
								}
							}
						}
					}
					v243 = lda_u32_o(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v168);
					v244 = if5801015cba64859(cx, fp.wrapping_add(33280), v168, a1, v195, v237, a7, a8, a9);
					v245 = lo::<1, 2>(v244);
					v247 = lo::<1, 2>(shr64(v244, (32u64 as u32) % 64));
					v248 = i1875595e98f43883(cx, fp.wrapping_add(33280), v168, v195, v247, v245);
					(v255, v256, v257) = (v168, v248, splat(0u32 as u32));
					'l27: loop {
						'b36: {
							v258 = any(&v255);
							if v258 {
								v264 = cne_r(v256, splat(4294967295u32 as u32));
								v265 = and_r(v255, v264);
								v266 = any(&v265);
								if v266 {
									'b47: {
										v269 = ic40020fa08885719(cx, fp.wrapping_add(33280), v265, a1, v195, v237, a7, a8, a9, v256);
										v270 = v269;
										v271 = and_r(v265, v270);
										v272 = any(&v271);
										if v272 {
											'b53: {
												v276 = ne64(a11, splat64(0u64 as u64));
												v277 = and_r(v271, v276);
												v278 = any(&v277);
												if v278 {
													ie6df6516aec065d4(cx, fp.wrapping_add(33280), v277, a7, a8, a11, add_r(a12, v257), splat((1i64 as i32) as u32), v243, v256);
													break 'b53;
												} else {
													break 'b53;
												}
											}
											v290 = bsl_r(v271, add_r(v257, splat(1u32 as u32)), v257);
											v281 = v290;
											break 'b47;
										} else {
											v281 = v257;
											break 'b47;
										}
									}
									v282 = bic_r(v265, v166);
									v283 = any(&v282);
									if v283 {
										v292 = i4e7d7c87dc283d48(cx, fp.wrapping_add(33280), v282, v195, v247, v245, v256);
										(v255, v256, v257) = (v282, v292, v281);
										continue 'l27;
									} else {
										v260 = v281;
										break 'b36;
									}
								} else {
									v260 = v257;
									break 'b36;
								}
							} else {
								v260 = v257;
								break 'b36;
							}
						}
						v261 = bsl_r(v168, v260, v167);
						v96 = v261;
						break 'b5;
					}
				} else {
					v96 = v167;
					break 'b5;
				}
			} else {
				v96 = splat(v105 as u32);
				break 'b5;
			}
		} else {
			v94 = ib5724d3e44cf6a49(cx, fp.wrapping_add(0), v6, v38, v42, v47, v52, v57, v62, v67, v72, a8, a9, a10, v77, a12);
			v96 = v94;
			break 'b5;
		}
	}
	return v96;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fd78bb25ac90b7e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i3366ae87bd1ac35b(cx, fp.wrapping_add(2048), v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10060c42f2bf1671(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v15: i64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v236: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v101: u64;
	let mut v105: u64;
	let mut v107: i64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v237: u64;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v159: R<2>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v232: R<1>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = { let w0 = words1(a1); let w1 = words1(v26); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
		v28 = lda_u32(v25, v3);
		v30 = and_r(({ let w0 = words1(a1); let w1 = words1(v28); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = R([{ let r = 0usize; vshlq_u32(({ let w0 = words1(a1); let w1 = words1(v31); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }).0[r], vdupq_n_s32(-1)) }]);
		v34 = fla((fp as u64).wrapping_add(12544), 4);
		v236 = (fp as u64).wrapping_add(12544);
		v35 = add64(a0, splat64(248u64 as u64));
		v36 = fla((fp as u64).wrapping_add(13568), 4);
		v37 = (l64(v35)[first(&v3) & 7] as u64);
		v39 = eq64(v35, splat64(v37 as u64));
		v40 = bic_r(v3, v39);
		v41 = any(&v40);
		if v41 {
			i6ce4e2c326db71ae(cx, fp.wrapping_add(22016), v3, v35, v33, v30);
			v44 = fla((fp as u64).wrapping_add(27136), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		} else {
			ie463d551f7ff8fa8(cx, fp.wrapping_add(22016), v3, v37, v33, v30);
			v48 = fla((fp as u64).wrapping_add(27136), 4);
			cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		}
	}
	cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(13568), &v3, 32);
	v53 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v54 = mul_r(v27, splat(128u32 as u32));
	v55 = add_r(v54, splat(128u32 as u32));
	v57 = clt_r(v53, v55);
	v58 = bic_r(v3, v57);
	v59 = bsl_r(v58, v55, v53);
	v61 = cge_r(v54, v59);
	v62 = and_r(v3, v61);
	v63 = bic_r(v3, v62);
	v64 = any(&v63);
	if v64 {
		'b8: {
			v66 = ic0e3e81078272ad4(cx, fp.wrapping_add(22016), v63, a0, v236, splat(0u32 as u32));
			v68 = ic0e3e81078272ad4(cx, fp.wrapping_add(22016), v63, a0, v236, sub_r(v53, splat(1u32 as u32)));
			v69 = iad9dcfeb506facf1(cx, fp.wrapping_add(22016), v63, v66, v68, v53);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = ic0e3e81078272ad4(cx, fp.wrapping_add(22016), v73, a0, v236, sub_r(v54, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v15 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = fla((fp as u64).wrapping_add(16384), 16);
		v85 = (!0u64);
		v86 = (fp as u64).wrapping_add(22528);
		v87 = v86.wrapping_add(0u64);
		(((v87 as u64)) as *mut u64).write_unaligned(v85);
		v89 = v86.wrapping_add(8u64);
		(((v89 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v91 = (fp as u64).wrapping_add(16896);
		core::ptr::copy((v86 as u64) as *const u8, (v91 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(16384), iota(0), 16), [(v91 as u64); 8], &v63, 16);
		v95 = (((v91.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v97 = (((v91.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v98 = fla((fp as u64).wrapping_add(17408), 16);
		(((v87 as u64)) as *mut u64).write_unaligned(0u64);
		(((v89 as u64)) as *mut i64).write_unaligned(v70);
		v101 = (fp as u64).wrapping_add(17920);
		core::ptr::copy((v86 as u64) as *const u8, (v101 as u64) as *mut u8, 16);
		cpy(at((fp as u64).wrapping_add(17408), iota(0), 16), [(v101 as u64); 8], &v63, 16);
		v105 = (((v101.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v107 = (((v101.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		(v109, v110, v111, v112, v113, v114, v115, v116, v117, v118) = (v63, v54, splat64((9223372036854775807i64 as i64) as u64), splat64(v70 as u64), v83, splat(0u32 as u32), splat64(v95 as u64), splat64(v97 as u64), splat64(v105 as u64), splat64(v107 as u64));
		'l9: loop {
			'b14: {
				v119 = any(&v109);
				if v119 {
					v176 = clt_r(v110, v59);
					v177 = and_r(v109, v176);
					v178 = any(&v177);
					if v178 {
						v181 = ic0e3e81078272ad4(cx, fp.wrapping_add(22016), v177, a0, v236, v110);
						v183 = lt64s(v181, v111);
						v184 = bic_r(v177, v183);
						v186 = bsl_w(v177, bsl_w(v184, v111, v181), v111);
						v188 = lt64s(v112, v181);
						v189 = bic_r(v177, v188);
						v191 = bsl_w(v177, bsl_w(v189, v112, v181), v112);
						v192 = ceq_r(v110, splat(0u32 as u32));
						v195 = orr_r(v192, ne64(v181, v113));
						v196 = bic_r(v177, v195);
						v199 = bsl_r(v177, add_r(v114, bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32))), v114);
						v200 = bsl_w(v177, v181, v113);
						v201 = fla((fp as u64).wrapping_add(19200), 4);
						v237 = (fp as u64).wrapping_add(19200);
						v202 = fla((fp as u64).wrapping_add(19712), 4);
						i03330184aa8408e0(cx, fp.wrapping_add(22016), v177, v181, v66, v110, v69);
						v204 = fla((fp as u64).wrapping_add(26624), 4);
						cpyw((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(26624), &v177, 16);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(19712), &v177, 16);
						v207 = fla((fp as u64).wrapping_add(20224), 16);
						if3daa598cfaa63c9(cx, fp.wrapping_add(22016), v177, v84, v237);
						v209 = fla((fp as u64).wrapping_add(23552), 16);
						cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(20224), &v177, 16);
						v213 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v216 = bsl_w(v177, v213, v115);
						v217 = bsl_w(v177, v215, v116);
						v218 = fla((fp as u64).wrapping_add(20736), 16);
						i057a00b0fcd33abf(cx, fp.wrapping_add(22016), v177, v98, v237);
						cpyb((fp as u64).wrapping_add(20736), (fp as u64).wrapping_add(23552), &v177, 16);
						cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(20736), &v177, 16);
						v223 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v225 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v226 = bsl_w(v177, v223, v117);
						v227 = bsl_w(v177, v225, v118);
						v228 = bic_r(v177, v62);
						v229 = any(&v228);
						if v229 {
							v232 = add_r(v110, splat(1u32 as u32));
							(v109, v110, v111, v112, v113, v114, v115, v116, v117, v118) = (v228, v232, v186, v191, v200, v199, v216, v217, v226, v227);
							continue 'l9;
						} else {
							(v121, v122, v123, v124, v125, v126, v127) = (v186, v191, v216, v217, v226, v227, v199);
							break 'b14;
						}
					} else {
						(v121, v122, v123, v124, v125, v126, v127) = (v111, v112, v115, v116, v117, v118, v114);
						break 'b14;
					}
				} else {
					(v121, v122, v123, v124, v125, v126, v127) = (v111, v112, v115, v116, v117, v118, v114);
					break 'b14;
				}
			}
			v128 = fla((fp as u64).wrapping_add(22016), 104);
			cpy(at((fp as u64).wrapping_add(22016), iota(0), 104), l64(v35), &v63, 104);
			v130 = fla((fp as u64).wrapping_add(22060), 104);
			v131 = ld_u32(((fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v133 = add_r(mul_r(splat(2u32 as u32), v33), v30);
			v134 = fla((fp as u64).wrapping_add(22108), 104);
			v135 = ld_u32(((fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v139 = add_r(v131, mul_r(add_r(mul_r(v133, v135), v27), splat(64u32 as u32)));
			v140 = lda_u64(v35, v63);
			sta_u64_o(add64(v140, cat_w(v139, R([vdupq_n_u32(0); 1]))), v63, v121);
			v144 = lda_u64(v35, v63);
			sta_u64_o(add64(v144, cat_w(add_r(v139, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v122);
			v149 = lda_u64(v35, v63);
			sta_u64_o(add64(v149, cat_w(add_r(v139, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v123);
			v154 = lda_u64(v35, v63);
			sta_u64_o(add64(v154, cat_w(add_r(v139, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v124);
			v159 = lda_u64(v35, v63);
			sta_u64_o(add64(v159, cat_w(add_r(v139, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v125);
			v164 = lda_u64(v35, v63);
			sta_u64_o(add64(v164, cat_w(add_r(v139, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v126);
			v169 = lda_u64(v35, v63);
			sta_u32_o(add64(v169, cat_w(add_r(v139, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v127);
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i105c2b2669114a73(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v19: u32;
	let mut v30: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v111: u32;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v30 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v33 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v34 = ceq_r(v33, splat(6u32 as u32));
		v37 = orr_r(v34, ceq_r(v33, splat(8u32 as u32)));
		v38 = and_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			v41 = i4c369163570aff46(cx, fp.wrapping_add(29696), v38, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v44, v45) = (v38, v41);
			break 'b3;
		} else {
			(v44, v45) = (v15, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v46 = bic_r(v3, v44);
		v47 = any(&v46);
		if v47 {
			'b11: {
				v49 = a7.wrapping_add(324u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v50 as u32), a8), splat(0u32 as u32))));
				v57 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v46, v54), 1);
				v59 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v61 = add_r(splat(v59 as u32), mul_r(splat(4u32 as u32), v57));
				v64 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v61), 1);
				v65 = add_r(v64, splat(20u32 as u32));
				v68 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v65), 1);
				v70 = ceq_r(v68, splat(0u32 as u32));
				v71 = and_r(v46, v70);
				v72 = any(&v71);
				if v72 {
					v77 = ceq_r(v33, splat(3u32 as u32));
					v80 = orr_r(v77, ceq_r(v33, splat(4u32 as u32)));
					v81 = and_r(v71, v80);
					v82 = bsl_r(v81, splat(1u32 as u32), v45);
					v83 = orr_r(v44, v81);
					v84 = bic_r(v71, v83);
					v85 = any(&v84);
					if v85 {
						'b16: {
							v93 = cne_r(v33, splat(1u32 as u32));
							v96 = and_r(v93, cne_r(v33, splat(2u32 as u32)));
							v97 = and_r(v84, v96);
							v98 = any(&v97);
							if v98 {
								v101 = i4c369163570aff46(cx, fp.wrapping_add(29696), v97, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v102 = bsl_r(v97, v101, v82);
								v103 = orr_r(v83, v97);
								(v106, v107) = (v103, v102);
								break 'b16;
							} else {
								(v106, v107) = (v83, v82);
								break 'b16;
							}
						}
						v108 = bic_r(v84, v106);
						v109 = any(&v108);
						if v109 {
							v111 = (((v49 as u64)) as *const u32).read_unaligned();
							v115 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v111 as u32), a8), splat(1u32 as u32))));
							v118 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v108, v115), 1);
							v119 = fla((fp as u64).wrapping_add(10240), 176);
							v120 = fla((fp as u64).wrapping_add(15872), 176);
							i66205a140f26b2ba(cx, fp.wrapping_add(29696), v108, splat64(a0 as u64), splat64(a2 as u64), v118, a3, v30);
							v122 = fla((fp as u64).wrapping_add(47616), 176);
							cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(47616), &v108, 176);
							cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(15872), &v108, 176);
							v128 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v118), splat(0u32 as u32))));
							v131 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v108, v128), 1);
							v133 = if1373281c8a69409(cx, fp.wrapping_add(29696), v108, splat64(a1 as u64), v119, v131, splat64(a7 as u64), a8, a9);
							v134 = bsl_r(v108, v133, v107);
							v135 = orr_r(v106, v108);
							(v88, v89) = (v135, v134);
							break 'b11;
						} else {
							(v88, v89) = (v106, v107);
							break 'b11;
						}
					} else {
						(v88, v89) = (v83, v82);
						break 'b11;
					}
				} else {
					(v88, v89) = (v44, v45);
					break 'b11;
				}
			}
			v90 = bic_r(v46, v88);
			v91 = any(&v90);
			if v91 {
				'b21: {
					v139 = ceq_r(v33, splat(1u32 as u32));
					v140 = and_r(v90, v139);
					v141 = any(&v140);
					if v141 {
						v144 = fla((fp as u64).wrapping_add(38144), 288);
						i852177f66d222ca2(cx, fp.wrapping_add(56832), v140, a0, a1, a4, a7, a8, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
						v146 = fla((fp as u64).wrapping_add(76288), 288);
						cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(76288), &v140, 288);
						v148 = fla((fp as u64).wrapping_add(47616), 288);
						cpyb((fp as u64).wrapping_add(47616), (fp as u64).wrapping_add(38144), &v140, 288);
						v150 = fla((fp as u64).wrapping_add(9984), 288);
						cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(47616), &v140, 288);
						v152 = idf5baf051f3d6806(cx, fp.wrapping_add(29696), v140, v150, a9);
						v153 = bsl_r(v140, v152, v89);
						v154 = orr_r(v88, v140);
						(v157, v158) = (v154, v153);
						break 'b21;
					} else {
						(v157, v158) = (v88, v89);
						break 'b21;
					}
				}
				v159 = bic_r(v90, v157);
				v160 = any(&v159);
				if v160 {
					'b26: {
						v163 = ceq_r(v33, splat(2u32 as u32));
						v164 = and_r(v159, v163);
						v165 = any(&v164);
						if v165 {
							v168 = fla((fp as u64).wrapping_add(19200), 4);
							{ let p = ((fp as u64).wrapping_add(19200)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v164.0[r], v.0[r], o)); } }
							v170 = fla((fp as u64).wrapping_add(19456), 4);
							{ let p = ((fp as u64).wrapping_add(19456)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v164.0[r], v.0[r], o)); } }
							v172 = fla((fp as u64).wrapping_add(38144), 288);
							i852177f66d222ca2(cx, fp.wrapping_add(56832), v164, a0, a1, a4, a7, a8, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
							v174 = fla((fp as u64).wrapping_add(76288), 288);
							cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(76288), &v164, 288);
							v176 = fla((fp as u64).wrapping_add(47616), 288);
							cpyb((fp as u64).wrapping_add(47616), (fp as u64).wrapping_add(38144), &v164, 288);
							v178 = fla((fp as u64).wrapping_add(19712), 288);
							cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(47616), &v164, 288);
							v180 = i954fdfd457e96601(cx, fp.wrapping_add(29696), v164, v178, a9, v168, v170);
							v181 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19200)) as *const u32).add(8 * r)) }]);
							v182 = bsl_r(v164, v181, v158);
							v183 = orr_r(v157, v164);
							(v186, v187) = (v183, v182);
							break 'b26;
						} else {
							(v186, v187) = (v157, v158);
							break 'b26;
						}
					}
					v188 = bic_r(v159, v186);
					v189 = any(&v188);
					if v189 {
						v191 = ceq_r(v33, splat(3u32 as u32));
						v194 = orr_r(v191, ceq_r(v33, splat(4u32 as u32)));
						v195 = and_r(v188, v194);
						v196 = bsl_r(v195, splat(1u32 as u32), v187);
						v197 = orr_r(v186, v195);
						v198 = bic_r(v188, v197);
						v199 = any(&v198);
						if v199 {
							v202 = i4c369163570aff46(cx, fp.wrapping_add(29696), v198, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v203 = bsl_r(v198, v202, v196);
							v75 = v203;
							break 'b8;
						} else {
							v75 = v196;
							break 'b8;
						}
					} else {
						v75 = v187;
						break 'b8;
					}
				} else {
					v75 = v158;
					break 'b8;
				}
			} else {
				v75 = v89;
				break 'b8;
			}
		} else {
			v75 = v45;
			break 'b8;
		}
	}
	return v75;
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1091f6873c51259b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v16: R<1>;
	let mut v50: R<1>;
	let mut v60: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<1>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: u32;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<1>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v162: bool;
	let mut v164: u32;
	let mut v169: i64;
	let mut v170: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v232: R<1>;
	let mut v229: u32;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v253: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v259: u64;
	let mut v260: u32;
	let mut v265: u32;
	let mut v268: u32;
	let mut v209: u32;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v279: u32;
	let mut v212: u64;
	let mut v245: u32;
	let mut v271: u32;
	let mut v272: u32;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v321: u32;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: u32;
	let mut v307: u32;
	let mut v324: u32;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v309: u32;
	let mut v334: u32;
	let mut v336: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v348: u32;
	let mut v346: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v358: u64;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v366: bool;
	let mut v370: u32;
	let mut v371: u32;
	let mut v377: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v393: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v614: u64;
	let mut v615: u64;
	let mut v411: R<1>;
	let mut v414: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v470: R<1>;
	let mut v471: u32;
	let mut v472: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v480: u64;
	let mut v481: u64;
	let mut v482: u32;
	let mut v491: u32;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v526: R<1>;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v498: u32;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v606: u32;
	let mut v542: R<1>;
	let mut v543: u32;
	let mut v546: R<2>;
	let mut v548: u64;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v559: R<1>;
	let mut v563: bool;
	let mut v567: u32;
	let mut v575: u32;
	let mut v576: R<1>;
	let mut v577: u32;
	let mut v578: R<1>;
	let mut v580: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v595: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v60 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(8704);
	v77 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(29696), v16);
	v79 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i1589d6829c219f01(cx, fp.wrapping_add(29696), v16, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i31c96e1c255d59d3(cx, fp.wrapping_add(29696), v16, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v16, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words1(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = i66e97e4abdc83e73(cx, fp.wrapping_add(29696), v16, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b20: {
					v154 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v155 = i66e97e4abdc83e73(cx, fp.wrapping_add(29696), v16, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = i66e97e4abdc83e73(cx, fp.wrapping_add(29696), v16, v76, v157);
					if v106 {
						if v106 {
							v184 = v158.wrapping_add(328u64);
							v185 = (((v184 as u64)) as *const u64).read_unaligned();
							if ((0u32 < ((v185 as u32)))) {
								v164 = 0u32;
								'l25: loop {
									'b32: {
										v169 = (((v158.wrapping_add(((336u32.wrapping_add(8u32.wrapping_mul(v164)) as u64))) as u64)) as *const i64).read_unaligned();
										v170 = (v169 as u32);
										v171 = fla((fp as u64).wrapping_add(30208), 16);
										zrob((fp as u64).wrapping_add(30208), &v105, 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 16)) as *mut u8);
										v174 = fla((fp as u64).wrapping_add(30212), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30212)).wrapping_add(j as u64 * 16)) as *mut u8);
										v176 = fla((fp as u64).wrapping_add(30216), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30216)).wrapping_add(j as u64 * 16)) as *mut u8);
										v178 = fla((fp as u64).wrapping_add(30220), 16);
										stj_u32(v105, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30220)).wrapping_add(j as u64 * 16)) as *mut u8);
										v180 = (l64(v171)[first(&v105) & 7] as u64);
										v181 = ie4896b78e04c89e7(cx, fp.wrapping_add(31232), v105, v155, v170, 0u32, v180);
										if ((v181 == 4294967295u32)) {
											break 'b32;
										} else {
											if v106 {
												(((v155.wrapping_add(((v181 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v200 = v155.wrapping_add(((v181.wrapping_add(8u32) as u64)));
												v201 = v155.wrapping_add(376u64);
												v202 = (((v201 as u64)) as *const u64).read_unaligned();
												(((v200 as u64)) as *mut u32).write_unaligned(((v202 as u32)));
												(((v201 as u64)) as *mut u64).write_unaligned(((v181 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v106 {
										v209 = v164.wrapping_add(1u32);
										if v106 {
											v212 = (((v184 as u64)) as *const u64).read_unaligned();
											if ((v209 < ((v212 as u32)))) {
												v164 = v209;
												continue 'l25;
											} else {
												break 'b20;
											}
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								}
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v162 = any(&v16);
				if v162 {
					'b31: {
						if v162 {
							(v222, v223, v224) = (v16, 0u32, v50);
							'l30: loop {
								'b41: {
									v229 = (((base_on(&v222, (v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v223)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v229 == 4294967295u32)) {
										v238 = orr_r(v224, v222);
										v241 = v238;
										break 'b41;
									} else {
										v241 = v224;
										break 'b41;
									}
								}
								v242 = bic_r(v222, v241);
								v243 = any(&v242);
								if v243 {
									v245 = v223.wrapping_add(1u32);
									if v243 {
										if ((v245 < 9u32)) {
											(v222, v223, v224) = (v242, v245, v241);
											continue 'l30;
										} else {
											v232 = v241;
											break 'b31;
										}
									} else {
										v232 = v241;
										break 'b31;
									}
								} else {
									v232 = v241;
									break 'b31;
								}
							}
						} else {
							v232 = v50;
							break 'b31;
						}
					}
					v233 = bic_r(v16, v232);
					v234 = any(&v233);
					if v234 {
						'b50: {
							v253 = (fp as u64).wrapping_add(29696);
							core::ptr::copy((v76 as u64) as *const u8, (v253 as u64) as *mut u8, 176);
							v255 = (((v93 as u64)) as *const u64).read_unaligned();
							v257 = i66e97e4abdc83e73(cx, fp.wrapping_add(36352), v233, v253, ((v255 as u32)));
							v259 = (((v257.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v260 = (v259 as u32);
							v265 = (((v147.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v260)) as u64))) as u64)) as *const u32).read_unaligned();
							v268 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
							if v234 {
								if ((0u32 < v260)) {
									(v271, v272) = (0u32, 0u32);
									'l55: loop {
										'b63: {
											v273 = add_r(splat(v271 as u32), a30);
											v274 = clt_r(v273, splat(v260 as u32));
											v275 = v274;
											v276 = and_r(v233, v275);
											v277 = any(&v276);
											if v277 {
												v291 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v273), splat(0u32 as u32))));
												v294 = ld_u64((0u64.wrapping_add((v257 as u64))) as *const u8, ix_on(v276, v291), 1);
												v297 = ia222408a962ea6ae(cx, fp.wrapping_add(29696), v276, v155, (lo::<1, 2>(v294)));
												v299 = bsl_r(v276, ceq_r(v297, splat(4294967295u32 as u32)), v274);
												v302 = v299;
												break 'b63;
											} else {
												v302 = v274;
												break 'b63;
											}
										}
										v303 = v302;
										v304 = bic_r(v233, v303);
										v306 = i8e40625a592b06d0(cx, fp.wrapping_add(29696), v233, bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v307 = v272.wrapping_add(v306);
										if v234 {
											v309 = v271.wrapping_add(a31);
											if v234 {
												if ((v309 < v260)) {
													(v271, v272) = (v309, v307);
													continue 'l55;
												} else {
													v279 = v307;
													break 'b50;
												}
											} else {
												v279 = v307;
												break 'b50;
											}
										} else {
											v279 = v307;
											break 'b50;
										}
									}
								} else {
									v279 = 0u32;
									break 'b50;
								}
							} else {
								v279 = 0u32;
								break 'b50;
							}
						}
						'b62: {
							v280 = and_r(v233, v104);
							v281 = any(&v280);
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned(v279);
								break 'b62;
							} else {
								break 'b62;
							}
						}
						'b68: {
							v321 = (((v118 as u64)) as *const u32).read_unaligned();
							if v281 {
								v324 = i64fdf724a6ca5e5f(cx, fp.wrapping_add(29696), v280, v155, v321);
								v325 = bsl_r(v280, splat(v324 as u32), splat(0u32 as u32));
								v328 = v325;
								break 'b68;
							} else {
								v328 = splat(0u32 as u32);
								break 'b68;
							}
						}
						'b75: {
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned((words1(v328)[last(&v280)] as u32));
								break 'b75;
							} else {
								break 'b75;
							}
						}
						'b78: {
							v334 = (((v118 as u64)) as *const u32).read_unaligned();
							v336 = i782c2652971fb609(cx, fp.wrapping_add(29696), v233, v155, v321);
							v338 = (((v155.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
							v339 = (v338 as u32);
							if ((v339 == 0u32)) {
								v348 = 0u32;
								break 'b78;
							} else {
								v346 = (((v155.wrapping_add(((v339.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v348 = v346;
								break 'b78;
							}
						}
						'b81: {
							if ((v336 != v348)) {
								v352 = 32u32.wrapping_add(4u32.wrapping_mul(v336));
								v355 = v352;
								break 'b81;
							} else {
								v355 = 0u32;
								break 'b81;
							}
						}
						'b84: {
							v356 = v155.wrapping_add(352u64);
							v357 = (((v356 as u64)) as *const u64).read_unaligned();
							v358 = 384u64.wrapping_add(v357);
							v360 = v358.wrapping_add(((v355 as u64)));
							v361 = v321.wrapping_sub(v334);
							v362 = (v361 as u64);
							v366 = i420471b791297785(cx, fp.wrapping_add(29696), v233, v101, 13u32, v360.wrapping_add(v362.wrapping_mul(((v268 as u64)))));
							if v366 {
								v370 = 1u32;
								break 'b84;
							} else {
								v370 = 0u32;
								break 'b84;
							}
						}
						'b87: {
							v371 = i302bed9989a9f686(cx, fp.wrapping_add(29696), v233, v370, a30, a31, a27);
							if v281 {
								(((v118 as u64)) as *mut u32).write_unaligned(v371);
								break 'b87;
							} else {
								break 'b87;
							}
						}
						v377 = (((v118 as u64)) as *const u32).read_unaligned();
						if ((v377 == 0u32)) {
							return ;
						} else {
							if v234 {
								'b94: {
									if ((v355 != 0u32)) {
										ie4e57059ef5c0adf(cx, fp.wrapping_add(29696), v233, v155, v336, a30, a31);
										break 'b94;
									} else {
										break 'b94;
									}
								}
								'b99: {
									v389 = (((v356 as u64)) as *const u64).read_unaligned();
									v391 = 384u32.wrapping_add(((v389 as u32)));
									if v234 {
										if ((0u32 < v260)) {
											(v393, v394, v395) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
											'l100: loop {
												'b107: {
													v396 = add_r(splat(v393 as u32), a30);
													v397 = clt_r(v396, splat(v260 as u32));
													v398 = v397;
													v399 = and_r(v233, v398);
													v400 = any(&v399);
													if v400 {
														v411 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v396), splat(0u32 as u32))));
														v414 = ld_u64((0u64.wrapping_add((v257 as u64))) as *const u8, ix_on(v399, v411), 1);
														v417 = bsl_r(v399, (lo::<1, 2>(v414)), splat(0u32 as u32));
														v418 = ia222408a962ea6ae(cx, fp.wrapping_add(29696), v399, v155, v417);
														v419 = bsl_r(v399, v418, splat(4294967295u32 as u32));
														v421 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v396));
														v424 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v399, v421), 1);
														v425 = bsl_r(v399, v424, splat(0u32 as u32));
														(v428, v429, v430) = (v419, v425, v417);
														break 'b107;
													} else {
														(v428, v429, v430) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b107;
													}
												}
												'b110: {
													v432 = and_r(v397, ceq_r(v428, splat(4294967295u32 as u32)));
													v433 = fla((fp as u64).wrapping_add(26624), 8);
													v434 = v432;
													v435 = bic_r(v233, v434);
													v436 = bsl_r(v435, splat(0u32 as u32), splat(1u32 as u32));
													v437 = fla((fp as u64).wrapping_add(26880), 8);
													i75b5a0e5c2315c4b(cx, fp.wrapping_add(29696), v233, v436, a30, a31, a27);
													v439 = fla((fp as u64).wrapping_add(32768), 8);
													cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(32768), &v233, 8);
													cpyb((fp as u64).wrapping_add(26624), (fp as u64).wrapping_add(26880), &v233, 8);
													v442 = fla((fp as u64).wrapping_add(27136), 8);
													v443 = fla((fp as u64).wrapping_add(27392), 8);
													i75b5a0e5c2315c4b(cx, fp.wrapping_add(29696), v233, v429, a30, a31, a27);
													cpyb((fp as u64).wrapping_add(27392), (fp as u64).wrapping_add(32768), &v233, 8);
													cpyb((fp as u64).wrapping_add(27136), (fp as u64).wrapping_add(27392), &v233, 8);
													v448 = clt_r(v394, splat(v334 as u32));
													v449 = and_r(v233, v448);
													v450 = bic_r(v233, v448);
													v451 = any(&v449);
													if v451 {
														v453 = sub_r(splat(v334 as u32), v394);
														v454 = fla((fp as u64).wrapping_add(26628), 8);
														v455 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v457 = clt_r(v453, v455);
														v458 = bic_r(v449, v457);
														v459 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v460 = bsl_r(v458, v459, v453);
														v463 = v460;
														break 'b110;
													} else {
														v463 = splat(v60 as u32);
														break 'b110;
													}
												}
												'b114: {
													v464 = bsl_r(v450, splat(0u32 as u32), v463);
													if v281 {
														(v470, v471) = (v280, 0u32);
														'l113: loop {
															v472 = any(&v470);
															if v472 {
																v475 = clt_r(splat(v471 as u32), v464);
																v476 = and_r(v470, v475);
																v477 = any(&v476);
																if v477 {
																	v480 = v155.wrapping_add(376u64);
																	v481 = (((v480 as u64)) as *const u64).read_unaligned();
																	v482 = (v481 as u32);
																	(((a28.wrapping_add((((1u32.wrapping_add(v471) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v482);
																	v491 = (((v155.wrapping_add(((v482.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(((v480 as u64)) as *mut u64).write_unaligned(((v491 as u64)));
																	v494 = bic_r(v476, v232);
																	v495 = any(&v494);
																	if v495 {
																		v498 = v471.wrapping_add(1u32);
																		(v470, v471) = (v494, v498);
																		continue 'l113;
																	} else {
																		break 'b114;
																	}
																} else {
																	break 'b114;
																}
															} else {
																break 'b114;
															}
														}
													} else {
														break 'b114;
													}
												}
												'b123: {
													if v400 {
														'b126: {
															v501 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v502 = add_r(v394, v501);
															v504 = cne_r(v428, splat(4294967295u32 as u32));
															v505 = bic_r(v399, v504);
															v506 = any(&v505);
															if v506 {
																v518 = clt_r(v502, splat(v334 as u32));
																v519 = and_r(v505, v518);
																v520 = bic_r(v505, v518);
																v521 = ld_u32(((fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
																v522 = add_r(splat(1u32 as u32), v521);
																v526 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a28 as u64))) as *const u32, v522.0[r], v519.0[r]) }]);
																v531 = bsl_r(v505, bsl_r(v520, add_r(splat(v391 as u32), mul_r(sub_r(v502, splat(v334 as u32)), splat(v268 as u32))), v526), v428);
																v534 = v531;
																break 'b126;
															} else {
																v534 = v428;
																break 'b126;
															}
														}
														'b134: {
															v535 = ld_u32(((fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v536 = add_r(v395, v535);
															v537 = add_r(v534, splat(4u32 as u32));
															{ let i = words1(v537); stj_u32(v399, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v400 {
																(v542, v543) = (v399, 0u32);
																'l133: loop {
																	v546 = add64(add64(splat64(v155 as u64), cat_w(v534, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																	v548 = (2u32.wrapping_mul(v543) as u64);
																	{ let i = words1(v534); stj_u16(v542, splat(0u16 as u32), |j| ((0u64.wrapping_add((v155 as u64)).wrapping_add(8u64).wrapping_add((v548 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v551 = bic_r(v542, v232);
																	v552 = any(&v551);
																	if v552 {
																		v567 = v543.wrapping_add(1u32);
																		if v552 {
																			if ((v567 < 4u32)) {
																				(v542, v543) = (v551, v567);
																				continue 'l133;
																			} else {
																				break 'b134;
																			}
																		} else {
																			break 'b134;
																		}
																	} else {
																		break 'b134;
																	}
																}
															} else {
																break 'b134;
															}
														}
														'b144: {
															v554 = bic_r(v399, v232);
															v555 = add_r(v534, splat(24u32 as u32));
															{ let i = words1(v555); stj_u32(v554, splat(9u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v559 = add_r(v534, splat(28u32 as u32));
															{ let i = words1(v559); stj_u32(v554, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v563 = any(&v554);
															if v563 {
																v575 = 0u32;
																'l143: loop {
																	v576 = add_r(v534, splat(32u32 as u32));
																	v577 = 4u32.wrapping_mul(v575);
																	v578 = add_r(v576, splat(v577 as u32));
																	v580 = add64(splat64(v155 as u64), cat_w(v578, R([vdupq_n_u32(0); 1])));
																	v582 = ib5732592aab64b9e(cx, fp.wrapping_add(29696), v554, v147, v260, v265, add_r(v536, v429), v575);
																	v583 = ib5732592aab64b9e(cx, fp.wrapping_add(29696), v554, v147, v260, v265, v536, v575);
																	{ let i = words1(v578); stj_u32(v554, sub_r(v582, v583), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v563 {
																		v595 = v575.wrapping_add(1u32);
																		if v563 {
																			if ((v595 < 9u32)) {
																				v575 = v595;
																				continue 'l143;
																			} else {
																				break 'b144;
																			}
																		} else {
																			break 'b144;
																		}
																	} else {
																		break 'b144;
																	}
																}
															} else {
																break 'b144;
															}
														}
														{ let i = words1(v534); stj_u32(v554, v430, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v590 = and_r(v554, v434);
														v591 = any(&v590);
														if v591 {
															id7eac90632c22817(cx, fp.wrapping_add(29696), v590, v155, v534);
															break 'b123;
														} else {
															break 'b123;
														}
													} else {
														break 'b123;
													}
												}
												v509 = fla((fp as u64).wrapping_add(26628), 8);
												v510 = ld_u32(((fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
												v511 = add_r(v394, v510);
												v512 = fla((fp as u64).wrapping_add(27140), 8);
												v513 = ld_u32(((fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
												v514 = add_r(v395, v513);
												if v234 {
													v606 = v393.wrapping_add(a31);
													if v234 {
														if ((v606 < v260)) {
															(v393, v394, v395) = (v606, v511, v514);
															continue 'l100;
														} else {
															break 'b99;
														}
													} else {
														break 'b99;
													}
												} else {
													break 'b99;
												}
											}
										} else {
											break 'b99;
										}
									} else {
										break 'b99;
									}
								}
								if v281 {
									v614 = v155.wrapping_add(368u64);
									v615 = (((v614 as u64)) as *const u64).read_unaligned();
									(((v614 as u64)) as *mut u64).write_unaligned(v615.wrapping_add(((v321 as u64))));
									if ((v321 > v334)) {
										(((v356 as u64)) as *mut u64).write_unaligned(((v391.wrapping_add(v361.wrapping_mul(v268)).wrapping_sub(384u32) as u64)));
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

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10ae381b7a97e7a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i0e03d6ae07660ce6(cx, fp.wrapping_add(8192), v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i1d1fdd0ee77e41f2(cx, fp.wrapping_add(17920), v23, a0, v19, v20);
			v27 = fla((fp as u64).wrapping_add(14592), 80);
			i9cb7ffde911b880e(cx, fp.wrapping_add(17920), v23, a0, v26);
			v29 = fla((fp as u64).wrapping_add(26624), 80);
			cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v23, 80);
			v31 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(17920), v23, v27, v20, a4);
			v32 = bsl_w(v23, v31, splat64((0i64 as i64) as u64));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v35;
}

/// `k0_regex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10c6d8e4bdca0fba(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v17: u32;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v88: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v113: R<1>;
	let mut v114: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v206: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v307: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v260: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: i64;
	let mut v302: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v293: R<1>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a7)[first(&v2) & 7] as u64);
		v41 = eq64(a7, splat64(v39 as u64));
		v42 = bic_r(v2, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			'b7: {
				v46 = ic386b4326f08b7ef(cx, fp.wrapping_add(6656), v2, a0, a4, 30u32);
				v48 = cne_r(v46, splat(4294967295u32 as u32));
				v49 = and_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					v56 = add64(a0, splat64(8u64 as u64));
					v57 = lda_u64(v56, v49);
					v58 = add64(a0, splat64(40u64 as u64));
					v59 = lda_u64(v56, v49);
					v60 = ic738be5a630962a4(cx, fp.wrapping_add(7680), v49, v57, v58, v59, v46);
					(v84, v85, v86, v87) = (v49, v60, splat(0u32 as u32), splat(4294967295u32 as u32));
					'l6: loop {
						v88 = any(&v84);
						if v88 {
							v91 = cne_r(v85, splat(4294967295u32 as u32));
							v92 = and_r(v84, v91);
							v93 = any(&v92);
							if v93 {
								v96 = ie2fce6636e9e41a7(cx, fp.wrapping_add(6656), v92, a0, v85);
								v97 = v96;
								v98 = and_r(v92, v97);
								v100 = ceq_r(v86, splat(0u32 as u32));
								v101 = and_r(v98, v100);
								v102 = bsl_r(v101, v85, v87);
								v104 = bsl_r(v98, add_r(v86, splat(1u32 as u32)), v86);
								if v93 {
									v107 = i61a8cf79a0367925(cx, fp.wrapping_add(6656), v92, a0, v46, v85);
									(v84, v85, v86, v87) = (v92, v107, v104, v102);
									continue 'l6;
								} else {
									(v63, v64) = (v104, v102);
									break 'b7;
								}
							} else {
								(v63, v64) = (v86, v87);
								break 'b7;
							}
						} else {
							(v63, v64) = (v86, v87);
							break 'b7;
						}
					}
				} else {
					(v63, v64) = (splat(0u32 as u32), splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			'b14: {
				v65 = ne64(a5, splat64((0i64 as i64) as u64));
				v66 = v65;
				v67 = and_r(v2, v66);
				v69 = lda_u64(add64(a0, splat64(264u64 as u64)), v67);
				v70 = eq64(a5, v69);
				v71 = v70;
				v72 = bic_r(v67, v71);
				v73 = add64(a0, splat64(256u64 as u64));
				v74 = lda_u64(v73, v72);
				v75 = eq64(a5, v74);
				v80 = and_r(v65, orr_r(v70, and_r(v75, ceq_r(v63, splat(3u32 as u32)))));
				v81 = and_r(v2, v80);
				v82 = any(&v81);
				if v82 {
					sta_u32(a7, v81, a4);
					(v113, v114) = (v81, 19u32);
					break 'b14;
				} else {
					(v113, v114) = (v11, v17);
					break 'b14;
				}
			}
			v115 = bic_r(v2, v113);
			v116 = any(&v115);
			if v116 {
				'b21: {
					v118 = ceq_r(v64, splat(4294967295u32 as u32));
					v119 = v118;
					v120 = bic_r(v115, v119);
					v121 = any(&v120);
					if v121 {
						v124 = fla((fp as u64).wrapping_add(3072), 24);
						v125 = ib7a6a050937f0adc(cx, fp.wrapping_add(6656), v120, a0, v64, v124);
						v127 = bsl_r(v120, ceq_r(v125, R([vdupq_n_u32(0); 1])), v118);
						v130 = v127;
						break 'b21;
					} else {
						v130 = v118;
						break 'b21;
					}
				}
				v131 = v130;
				v132 = and_r(v115, v131);
				v133 = bsl_r(v132, splat(4294967295u32 as u32), splat(v114 as u32));
				v134 = orr_r(v113, v132);
				v135 = bic_r(v115, v134);
				v136 = any(&v135);
				if v136 {
					'b26: {
						v138 = and_r(v135, v66);
						v139 = add64(a0, splat64(248u64 as u64));
						v140 = lda_u64(v139, v138);
						v141 = eq64(a5, v140);
						v142 = v141;
						v143 = bic_r(v138, v142);
						v144 = lda_u64(v73, v143);
						v147 = and_r(v65, orr_r(v141, eq64(a5, v144)));
						v148 = v147;
						v149 = and_r(v135, v148);
						v150 = any(&v149);
						if v150 {
							v153 = fla((fp as u64).wrapping_add(3072), 24);
							v154 = ib24bb954e40b8f57(cx, fp.wrapping_add(6656), v149, v153);
							v155 = bsl_r(v149, v154, v147);
							v158 = v155;
							break 'b26;
						} else {
							v158 = v147;
							break 'b26;
						}
					}
					'b29: {
						v159 = v158;
						v160 = and_r(v135, v159);
						v161 = any(&v160);
						if v161 {
							sta_u32(a7, v160, a4);
							v164 = bsl_r(v160, splat(20u32 as u32), v133);
							v165 = orr_r(v134, v160);
							(v168, v169) = (v165, v164);
							break 'b29;
						} else {
							(v168, v169) = (v134, v133);
							break 'b29;
						}
					}
					v170 = bic_r(v135, v168);
					v171 = any(&v170);
					if v171 {
						v173 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
						v175 = orr_r(v173, eq64(a5, splat64((0i64 as i64) as u64)));
						v176 = v175;
						v177 = bic_r(v170, v176);
						v178 = lda_u64(v139, v177);
						v179 = ne64(a5, v178);
						v180 = v179;
						v181 = and_r(v177, v180);
						v182 = lda_u64(v73, v181);
						v186 = orr_r(v175, and_r(v179, ne64(a5, v182)));
						v187 = and_r(v170, v186);
						v188 = bsl_r(v187, splat(4294967295u32 as u32), v169);
						v189 = orr_r(v168, v187);
						v190 = bic_r(v170, v189);
						v191 = any(&v190);
						if v191 {
							v194 = add64(a0, splat64(8u64 as u64));
							v195 = lda_u64(v194, v190);
							v196 = add64(a0, splat64(40u64 as u64));
							v197 = lda_u64(v194, v190);
							v198 = ibac3efa6ee88d651(cx, fp.wrapping_add(6656), v190, v195, v196, v197, a2);
							v199 = add_r(a2, splat(1u32 as u32));
							(v202, v203) = (v190, v199);
							'l34: loop {
								'b39: {
									v204 = any(&v202);
									if v204 {
										v209 = clt_r(v203, v198);
										v210 = and_r(v202, v209);
										v211 = any(&v210);
										if v211 {
											'b44: {
												v214 = i998e6ff0ff3598fc(cx, fp.wrapping_add(7680), v210, a0, v203);
												v217 = cne_r(and_r(v214, splat(65535u32 as u32)), splat(42u32 as u32));
												v218 = and_r(v210, v217);
												v219 = bic_r(v210, v218);
												v220 = bic_r(v219, v189);
												v221 = any(&v220);
												if v221 {
													'b45: {
														v224 = fla((fp as u64).wrapping_add(3072), 24);
														v225 = fla((fp as u64).wrapping_add(4608), 24);
														v226 = (l64(a0)[first(&v220) & 7] as u64);
														v228 = eq64(a0, splat64(v226 as u64));
														v229 = bic_r(v220, v228);
														v230 = any(&v229);
														if v230 {
															ie8b0d375b3474386(cx, fp.wrapping_add(6656), v220, a0, v203);
															v237 = fla((fp as u64).wrapping_add(8192), 24);
															cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8192), &v220, 24);
															break 'b45;
														} else {
															i344c5cfff8f84cba(cx, fp.wrapping_add(6656), v220, v226, v203);
															v241 = fla((fp as u64).wrapping_add(8192), 24);
															cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8192), &v220, 24);
															break 'b45;
														}
													}
													v244 = i01a143f05599da78(cx, fp.wrapping_add(6656), v220, v224, v225);
													v246 = ceq_r(v244, splat(4294967295u32 as u32));
													v247 = and_r(v220, v246);
													v248 = orr_r(v218, v247);
													v249 = bic_r(v220, v248);
													v250 = bic_r(v249, v189);
													v251 = any(&v250);
													if v251 {
														(v255, v256, v257) = (v250, v199, splat(if false { u32::MAX } else { 0 }));
														'l50: loop {
															'b55: {
																v258 = any(&v255);
																if v258 {
																	v266 = clt_r(v256, v203);
																	v269 = and_r(v266, ceq_r(v257, R([vdupq_n_u32(0); 1])));
																	v270 = and_r(v255, v269);
																	v271 = any(&v270);
																	if v271 {
																		'b60: {
																			v274 = i998e6ff0ff3598fc(cx, fp.wrapping_add(7680), v270, a0, v256);
																			v276 = ceq_r(and_r(v274, splat(65535u32 as u32)), splat(42u32 as u32));
																			v277 = v276;
																			v278 = and_r(v270, v277);
																			v279 = any(&v278);
																			if v279 {
																				v282 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(6656), v278, a0, v256);
																				v283 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(6656), v278, a0, v203);
																				v285 = bsl_r(v278, eq64(v282, v283), v276);
																				v288 = v285;
																				break 'b60;
																			} else {
																				v288 = v276;
																				break 'b60;
																			}
																		}
																		v289 = bsl_r(v270, v288, v257);
																		v290 = bic_r(v270, v189);
																		v291 = any(&v290);
																		if v291 {
																			v293 = add_r(v256, splat(1u32 as u32));
																			(v255, v256, v257) = (v290, v293, v289);
																			continue 'l50;
																		} else {
																			v260 = v289;
																			break 'b55;
																		}
																	} else {
																		v260 = v257;
																		break 'b55;
																	}
																} else {
																	v260 = v257;
																	break 'b55;
																}
															}
															v262 = ceq_r(v260, R([vdupq_n_u32(0); 1]));
															v263 = and_r(v250, v262);
															v264 = any(&v263);
															if v264 {
																v297 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																v298 = cat_w(a2, R([vdupq_n_u32(0); 1]));
																v299 = sx64(a3);
																v300 = ((-1i64 as i32) as i64);
																v302 = cat_w(add_r(v63, v244), R([vdupq_n_u32(0); 1]));
																i056d08dfd9d42bc1(cx, fp.wrapping_add(6656), v263, a1, 2u32, v297, v298, v299, splat64(v300 as u64), v302, cat_w(v203, R([vdupq_n_u32(0); 1])));
																break 'b44;
															} else {
																break 'b44;
															}
														}
													} else {
														break 'b44;
													}
												} else {
													break 'b44;
												}
											}
											v233 = bic_r(v210, v189);
											v234 = any(&v233);
											if v234 {
												v307 = add_r(v203, splat(1u32 as u32));
												(v202, v203) = (v233, v307);
												continue 'l34;
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								}
								v206 = bsl_r(v190, splat(4294967295u32 as u32), v188);
								v54 = v206;
								break 'b5;
							}
						} else {
							v54 = v188;
							break 'b5;
						}
					} else {
						v54 = v169;
						break 'b5;
					}
				} else {
					v54 = v133;
					break 'b5;
				}
			} else {
				v54 = splat(v114 as u32);
				break 'b5;
			}
		} else {
			v52 = i886d903feb50f043(cx, fp.wrapping_add(0), v2, v30, v34, a2, a3, a4, a5, a6, v39);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11247f5232d9db07(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: i32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v23: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v50: u32;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v81: R<1>;
	let mut v115: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v105: u32;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0i32;
	(v18, v19, v20) = (v4, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v37 = lda_u32(add64(a1, splat64(56u64 as u64)), v18);
				v39 = clt_r(splat(v19 as u32), v37);
				v40 = and_r(v18, v39);
				v41 = any(&v40);
				if v41 {
					v44 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(7680), v40, a1, a2, splat(v19 as u32));
					v46 = i6d9471bc24792f2c(cx, fp.wrapping_add(7680), v40, 0u64, 0u32, v20, v44);
					v47 = bsl_w(v40, v46, v20);
					if v41 {
						v50 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v40, v50, v47);
						continue 'l1;
					} else {
						v23 = v47;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		v24 = i86097075667e1903(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v23, 24301u64);
		v25 = lda_u64(a0, v4);
		v27 = lda_u64_o(add64(v25, splat64(616u64 as u64)), v4);
		v29 = add64(v25, v27);
		v30 = lda_u64(a0, v4);
		v32 = lda_u32_o(add64(v30, splat64(632u64 as u64)), v4);
		v34 = and_r((lo::<1, 2>(v24)), v32);
		(v53, v54, v55, v56) = (v4, v34, splat(v16 as u32), v10);
		'l9: loop {
			'b13: {
				v60 = { let mut b = bits(&v53); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v29, mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v62 = ceq_r(v60, splat(0u32 as u32));
				v63 = and_r(v53, v62);
				v64 = bsl_r(v63, splat((0i64 as i32) as u32), v55);
				v65 = orr_r(v56, v63);
				v66 = bic_r(v53, v65);
				v67 = any(&v66);
				if v67 {
					(v76, v77, v78) = (v66, 0u32, splat(if true { u32::MAX } else { 0 }));
					'l12: loop {
						'b20: {
							v79 = any(&v76);
							if v79 {
								v87 = lda_u32(add64(a1, splat64(56u64 as u64)), v76);
								v90 = and_r(clt_r(splat(v77 as u32), v87), v78);
								v91 = and_r(v76, v90);
								v92 = any(&v91);
								if v92 {
									v95 = lda_u64(a0, v91);
									v97 = ic3769cb257134eb6(cx, fp.wrapping_add(7680), v91, v95, sub_r(v60, splat(1u32 as u32)), splat(v77 as u32));
									v98 = i2ac8e2905bcdd4b0(cx, fp.wrapping_add(7680), v91, a1, a2, splat(v77 as u32));
									v100 = bsl_r(v91, eq64(v97, v98), v78);
									v101 = bic_r(v91, v65);
									v102 = any(&v101);
									if v102 {
										v105 = v77.wrapping_add(1u32);
										(v76, v77, v78) = (v101, v105, v100);
										continue 'l12;
									} else {
										v81 = v100;
										break 'b20;
									}
								} else {
									v81 = v78;
									break 'b20;
								}
							} else {
								v81 = v78;
								break 'b20;
							}
						}
						v82 = v81;
						v83 = and_r(v66, v82);
						v84 = any(&v83);
						if v84 {
							v108 = lda_u64(a0, v83);
							v109 = i5b64bcb3e21158fa(cx, fp.wrapping_add(7680), v83, v108, v54);
							v110 = bsl_r(v83, v109, v64);
							v111 = orr_r(v65, v83);
							(v71, v72) = (v111, v110);
							break 'b13;
						} else {
							(v71, v72) = (v65, v64);
							break 'b13;
						}
					}
				} else {
					(v71, v72) = (v65, v64);
					break 'b13;
				}
			}
			v73 = bic_r(v53, v71);
			v74 = any(&v73);
			if v74 {
				v115 = and_r(add_r(v54, splat(1u32 as u32)), v32);
				if v74 {
					(v53, v54, v55, v56) = (v73, v115, v72, v71);
					continue 'l9;
				} else {
					return v72;
				}
			} else {
				return v72;
			}
		}
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11295f65d42a386f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = ic386b4326f08b7ef(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(2048), v21, a0, v10);
			{ let v: R<2> = v24; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v21, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v21, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1134e30e0bc4595c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

