//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_close`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia24add7694451a68(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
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
							v59 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(12288), 4);
									v194 = (fp as u64).wrapping_add(12288);
									v73 = i1fca2495cc769a18(cx, fp.wrapping_add(16384), v67, a0, a1, splat(v29 as u32), v71, v194);
									v74 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v90 = i7117f07835d22f64(cx, fp.wrapping_add(16384), v77, a0, a1, splat(v29 as u32), v89);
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
										v103 = fla((fp as u64).wrapping_add(12544), 4);
										v197 = (fp as u64).wrapping_add(12544);
										v104 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v105 = fla((fp as u64).wrapping_add(14080), 4);
										v106 = (l64(a0)[first(&v100) & 15] as u64);
										v108 = eq64(a0, splat64(v106 as u64));
										v109 = bic_r(v100, v108);
										v110 = (l64(a1)[first(&v100) & 15] as u64);
										v112 = eq64(a1, splat64(v110 as u64));
										v113 = bic_r(v100, v112);
										v114 = orr_r(v109, v113);
										v115 = any(&v114);
										if v115 {
											i50e58c0b2d3e0d48(cx, fp.wrapping_add(16384), v100, a0, a1, splat(v29 as u32), v104);
											v119 = fla((fp as u64).wrapping_add(34304), 4);
											cpyw((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(34304), &v100, 48);
											break 'b22;
										} else {
											ia4d7d5d48a72b5bd(cx, fp.wrapping_add(16384), v100, v106, v110, v29, v104);
											v123 = fla((fp as u64).wrapping_add(34304), 4);
											cpyw((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(34304), &v100, 48);
											break 'b22;
										}
									}
									cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(14080), &v100, 48);
									v128 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v130 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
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
											v142 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v143 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v144 = i3eb939ef2350089a(cx, fp.wrapping_add(16384), v139, v197, v142, v143);
											{ let v: R<2> = v144; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v146 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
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
												v165 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(17920), v155, shr64(v162, (16u64 as u32) % 64), v163);
												v166 = bsl_w(v155, v165, v153);
												v169 = v166;
												break 'b27;
											} else {
												v169 = v153;
												break 'b27;
											}
										}
										{ let v: R<2> = v169; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v171 = 1u64.wrapping_shl(v60 as u32);
										v172 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										{ let v: R<2> = orr_r(v172, splat64(v171 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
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

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia28bc1045620eceb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = ie4f6a8738f4bdd35(cx, fp.wrapping_add(7168), v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = ib3620f85b849fb06(cx, fp.wrapping_add(7168), v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i476f61c3e29224d2(cx, fp.wrapping_add(0), v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2b734a75e081175(cx: Cx) {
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
	i0188579b1497ee3d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2c7240f6f31373b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v20: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, splat(a1 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					i026a0bc39dc77f50(cx, fp.wrapping_add(12288), v25, a0, v12);
					v31 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(splat(a2 as u32), v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(splat(a2 as u32), v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2d3068d513a2bc9(cx: Cx) {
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
	i6264c89fa5d5cb5e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2d746fe2efca8ac(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i4cecf906f559b83e(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2e724efca9ec3bd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v92: R<2>;
	v3 = k;
	v17 = 0u64;
	v18 = 0u32;
	v19 = false;
	(v21, v22, v23, v24, v25, v26, v27, v28) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v29 = any(&v21);
		if v29 {
			v32 = cne_r(v22, splat(4294967295u32 as u32));
			v33 = and_r(v21, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v37 = fla((fp as u64).wrapping_add(6912), 80);
					v38 = fla((fp as u64).wrapping_add(9472), 80);
					i026a0bc39dc77f50(cx, fp.wrapping_add(13312), v33, a0, v22);
					v40 = fla((fp as u64).wrapping_add(22016), 80);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(22016), &v33, 80);
					cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(22016), &v33, 80);
					v44 = ld_u64(((fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v46 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v48 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v50 = ld_u32(((fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v52 = cne_r(ld_u8(((fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v53 = bsl_w(v33, v44, v23);
					v54 = bsl_r(v33, v46, v24);
					v55 = bsl_r(v33, v48, v25);
					v56 = bsl_r(v33, v50, v26);
					v57 = bsl_r(v33, v52, v27);
					v59 = (((a2 as u32)) & 15u32);
					v60 = v57;
					v61 = and_r(v33, v60);
					v62 = bic_r(v33, v60);
					v63 = (a3 > 0u32);
					if v63 {
						v70 = lda_u64(add64(v53, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v59)) as u64)) as u64)), v61);
						v72 = bsl_r(v61, ne64(v70, splat64(0u64 as u64)), splat(if v63 { u32::MAX } else { 0 }));
						v75 = v72;
						break 'b8;
					} else {
						v75 = splat(if v63 { u32::MAX } else { 0 });
						break 'b8;
					}
				}
				'b11: {
					v76 = and_r(v75, splat(1));
					v77 = any(&v62);
					if v77 {
						v79 = iee5ef26c938a1541(cx, fp.wrapping_add(13312), v62, v37, splat64(a2 as u64), splat(a3 as u32));
						v81 = bsl_r(v62, and_r(v79, splat(1)), v76);
						v84 = v81;
						break 'b11;
					} else {
						v84 = v76;
						break 'b11;
					}
				}
				v86 = cne_r(v84, R([vdupq_n_u32(0); 1]));
				v87 = bic_r(v33, v86);
				v92 = bsl_w(v33, add64(v28, bsl_w(v87, cat_w(sub_r(v55, v54), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v28);
				(v21, v22, v23, v24, v25, v26, v27, v28) = (v33, v56, v53, v54, v55, v56, v57, v92);
				continue 'l1;
			} else {
				return v28;
			}
		} else {
			return v28;
		}
	}
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia32f69db62a5bd15(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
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
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ib5053ce2072de78e(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i06532b7f8679ea1c(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i8921a907d81c8bd6(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v44 as u64);
					break 'b6;
				} else {
					v47 = i2d640b7e84721731(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v47 as u64);
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia35eda69cc9be608(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	if91684ccd3fb49ce(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia36bd51a904162b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v23 = orr_r(v21, R([{ let r = 0usize; vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v24 = R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]);
			v26 = orr_r(v24, R([{ let r = 0usize; vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
			v36 = eor_r(v32, R([{ let r = 0usize; vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))) }]));
			v38 = eor_r(v34, R([{ let r = 0usize; vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v40 = eor_r(v36, R([{ let r = 0usize; vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = id3c63ca5a0079aac(cx, fp.wrapping_add(0), v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `sk_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3c5a389cfe2a2b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v8: u8;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u8;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: u8;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	'b5: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u8;
		v10 = (l64(a0)[first(&v2) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(8u64 as u64));
				v17 = lda_u32(v16, v2);
				v19 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
				v21 = cge_r(v17, v19);
				v22 = and_r(v2, v21);
				v23 = any(&v22);
				if v23 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v22, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					(v33, v34) = (v22, 0u8);
					break 'b6;
				} else {
					(v33, v34) = (v4, v8);
					break 'b6;
				}
			}
			v35 = bic_r(v2, v33);
			v36 = any(&v35);
			if v36 {
				v38 = lda_u64(a0, v35);
				v39 = lda_u32(v16, v35);
				sta_u32(v16, v35, add_r(v39, splat(1u32 as u32)));
				v44 = lda_u8_o(add64(v38, cat_w(v39, R([vdupq_n_u32(0); 1]))), v35);
				v45 = bsl_r(v35, v44, splat(v34 as u32));
				v27 = v45;
				break 'b5;
			} else {
				v27 = splat(v34 as u32);
				break 'b5;
			}
		} else {
			v25 = i0c5c49a0392bc3e0(cx, fp.wrapping_add(0), v2, v10);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `ic_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3d703921c6b9988(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<2>;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: R<2>;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v77: R<2>;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v160: R<2>;
	let mut v155: u64;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v214: R<1>;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v229: u64;
	let mut v230: R<2>;
	let mut v231: u64;
	let mut v232: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v162: i64;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v177: i64;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v185: u64;
	let mut v238: u64;
	let mut v346: u64;
	let mut v121: u64;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v205: R<2>;
	let mut v207: u64;
	let mut v210: u64;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v258: R<2>;
	let mut v259: u64;
	let mut v261: R<2>;
	let mut v264: u64;
	let mut v267: u64;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v354: R<2>;
	let mut v355: R<1>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v366: R<2>;
	let mut v367: u64;
	let mut v368: u64;
	let mut v369: R<2>;
	let mut v372: u64;
	let mut v375: u64;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v143: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v272: u64;
	let mut v380: u64;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: u64;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: u64;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<2>;
	let mut v321: R<1>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: u64;
	let mut v341: u64;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v402: R<2>;
	let mut v404: u64;
	let mut v407: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
					v45 = cat_w(a1, R([vdupq_n_u32(0); 1]));
					v46 = (v32 as u64);
					v47 = mul64(v45, splat64(v46 as u64));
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
				v57 = lo::<1, 2>(shr64(v47, (6u64 as u32) % 64));
				v59 = lo::<1, 2>(and_r(v47, splat64(63u64 as u64)));
				v60 = mul_r(splat(8u32 as u32), v57);
				v63 = ldg_u64_o((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v60), 1);
				v64 = add_r(v60, splat(8u32 as u32));
				v67 = ldg_u64_o((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v64), 1);
				v69 = shrv64(v63, and_r(lo::<1, 2>(cat_w(v59, R([vdupq_n_u32(0); 1]))), splat(63)));
				v70 = shl64(v67, (1u64 as u32) % 64);
				v77 = add64(splat64(v36 as u64), and_r(orr_r(v69, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v59), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v55 as u64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R([{ let r = 0usize; vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1)) }]);
									v109 = ibdd7b27288710bd8(cx, fp.wrapping_add(4096), v103, a0, v108);
									v111 = cle_r(v109, a1);
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 1]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<1, 2>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<1, 2>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ldg_u64_o((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ldg_u64_o((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<1, 2>(cat_w(v125, R([vdupq_n_u32(0); 1]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = splat64(0u64 as u64);
								break 'b25;
							} else {
								'b34: {
									v155 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
									v156 = cat_w(a1, R([vdupq_n_u32(0); 1]));
									v157 = (v32 as u64);
									v158 = mul64(v156, splat64(v157 as u64));
									if v150 {
										v185 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v207 = (!0u64);
											v185 = v207;
											break 'b34;
										} else {
											v210 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v185 = v210;
											break 'b34;
										}
									}
								}
								v187 = lo::<1, 2>(shr64(v158, (6u64 as u32) % 64));
								v189 = lo::<1, 2>(and_r(v158, splat64(63u64 as u64)));
								v190 = mul_r(splat(8u32 as u32), v187);
								v193 = ldg_u64_o((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v190), 1);
								v194 = add_r(v190, splat(8u32 as u32));
								v197 = ldg_u64_o((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v194), 1);
								v199 = shrv64(v193, and_r(lo::<1, 2>(cat_w(v189, R([vdupq_n_u32(0); 1]))), splat(63)));
								v200 = shl64(v197, (1u64 as u32) % 64);
								v205 = and_r(orr_r(v199, shlv64(v200, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v189), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v185 as u64));
								v160 = v205;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v166 = mul64(v163, splat64(((((v162 as u32)) as u64)) as u64));
						v167 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v171 = shl64(mul64(v167, splat64(v162.wrapping_shr((32i64 as i64) as u32) as u64)), (16u64 as u32) % 64);
						v175 = add64(splat64(v36 as u64), add64(v171, shr64(v166, (16u64 as u32) % 64)));
						v177 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v178 = add64(v175, splat64(v177 as u64));
						v180 = add64(v178, v160);
						v42 = v180;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v212 = i1c86176e51c8829d(cx, fp.wrapping_add(4096), v17, a0);
								v213 = (v212 as u64);
								v214 = R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))) }]);
								v216 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v217 = (v216 as u64);
								v218 = (v32 as u64);
								v223 = v217.wrapping_mul(v218).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v224 = (v213 as u64);
								v225 = cat_w(v214, R([vdupq_n_u32(0); 1]));
								v226 = mul64(v225, splat64(v218 as u64));
								if ((v32 == 0u32)) {
									v238 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v264 = (!0u64);
										v238 = v264;
										break 'b37;
									} else {
										v267 = 1u64.wrapping_shl(v218 as u32).wrapping_sub(1u64);
										v238 = v267;
										break 'b37;
									}
								}
							}
							'b50: {
								v240 = lo::<1, 2>(shr64(v226, (6u64 as u32) % 64));
								v242 = lo::<1, 2>(and_r(v226, splat64(63u64 as u64)));
								v243 = mul_r(splat(8u32 as u32), v240);
								v246 = ldg_u64_o((0u64.wrapping_add((v224 as u64))) as *const u8, ix_on(v17, v243), 1);
								v247 = add_r(v243, splat(8u32 as u32));
								v250 = ldg_u64_o((0u64.wrapping_add((v224 as u64))) as *const u8, ix_on(v17, v247), 1);
								v252 = shrv64(v246, and_r(lo::<1, 2>(cat_w(v242, R([vdupq_n_u32(0); 1]))), splat(63)));
								v253 = shl64(v250, (1u64 as u32) % 64);
								v258 = and_r(orr_r(v252, shlv64(v253, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v242), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v238 as u64));
								v259 = (v34 as u64);
								v261 = add64(splat64(v223 as u64), mul64(v225, splat64(v259 as u64)));
								if ((v34 == 0u32)) {
									v272 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v338 = (!0u64);
										v272 = v338;
										break 'b50;
									} else {
										v341 = 1u64.wrapping_shl(v259 as u32).wrapping_sub(1u64);
										v272 = v341;
										break 'b50;
									}
								}
							}
							v274 = lo::<1, 2>(shr64(v261, (6u64 as u32) % 64));
							v276 = lo::<1, 2>(and_r(v261, splat64(63u64 as u64)));
							v277 = mul_r(splat(8u32 as u32), v274);
							v280 = ldg_u64_o((0u64.wrapping_add((v224 as u64))) as *const u8, ix_on(v17, v277), 1);
							v281 = add_r(v277, splat(8u32 as u32));
							v284 = ldg_u64_o((0u64.wrapping_add((v224 as u64))) as *const u8, ix_on(v17, v281), 1);
							v286 = shrv64(v280, and_r(lo::<1, 2>(cat_w(v276, R([vdupq_n_u32(0); 1]))), splat(63)));
							v287 = shl64(v284, (1u64 as u32) % 64);
							v292 = and_r(orr_r(v286, shlv64(v287, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v276), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v272 as u64));
							v294 = lo::<1, 2>(and_r(v292, splat64(127u64 as u64)));
							v295 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
							v296 = shr64(v292, (7u64 as u32) % 64);
							v298 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
							v299 = cat_w(v294, R([vdupq_n_u32(0); 1]));
							v301 = add64(v296, mul64(v298, v299));
							v303 = ceq_r(v294, splat(0u32 as u32));
							v304 = bic_r(v17, v303);
							v306 = cge_r(v294, splat(64u32 as u32));
							v307 = bic_r(v304, v306);
							v308 = (!0u64);
							v312 = bsl_w(v304, bsl_w(v307, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v299), splat(63))), splat64(1u64 as u64)), splat64(v308 as u64)), splat64(0u64 as u64));
							v314 = lo::<1, 2>(shr64(v301, (6u64 as u32) % 64));
							v316 = lo::<1, 2>(and_r(v301, splat64(63u64 as u64)));
							v317 = mul_r(splat(8u32 as u32), v314);
							v320 = ldg_u64_o((0u64.wrapping_add((v295 as u64))) as *const u8, ix_on(v17, v317), 1);
							v321 = add_r(v317, splat(8u32 as u32));
							v324 = ldg_u64_o((0u64.wrapping_add((v295 as u64))) as *const u8, ix_on(v17, v321), 1);
							v326 = shrv64(v320, and_r(lo::<1, 2>(cat_w(v316, R([vdupq_n_u32(0); 1]))), splat(63)));
							v327 = shl64(v324, (1u64 as u32) % 64);
							v332 = and_r(orr_r(v326, shlv64(v327, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v316), R([vdupq_n_u32(0); 1]))), splat(63)))), v312);
							v334 = add64(splat64(v36 as u64), v258);
							v336 = add64(v334, v332);
							v42 = v336;
							break 'b3;
						} else {
							'b40: {
								v229 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
								v230 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v231 = (v34 as u64);
								v232 = mul64(v230, splat64(v231 as u64));
								if ((v34 == 0u32)) {
									v346 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v372 = (!0u64);
										v346 = v372;
										break 'b40;
									} else {
										v375 = 1u64.wrapping_shl(v231 as u32).wrapping_sub(1u64);
										v346 = v375;
										break 'b40;
									}
								}
							}
							'b53: {
								v348 = lo::<1, 2>(shr64(v232, (6u64 as u32) % 64));
								v350 = lo::<1, 2>(and_r(v232, splat64(63u64 as u64)));
								v351 = mul_r(splat(8u32 as u32), v348);
								v354 = ldg_u64_o((0u64.wrapping_add((v229 as u64))) as *const u8, ix_on(v17, v351), 1);
								v355 = add_r(v351, splat(8u32 as u32));
								v358 = ldg_u64_o((0u64.wrapping_add((v229 as u64))) as *const u8, ix_on(v17, v355), 1);
								v360 = shrv64(v354, and_r(lo::<1, 2>(cat_w(v350, R([vdupq_n_u32(0); 1]))), splat(63)));
								v361 = shl64(v358, (1u64 as u32) % 64);
								v366 = and_r(orr_r(v360, shlv64(v361, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v350), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v346 as u64));
								v367 = i1c86176e51c8829d(cx, fp.wrapping_add(4096), v17, a0);
								v368 = (v32 as u64);
								v369 = mul64(v366, splat64(v368 as u64));
								if ((v32 == 0u32)) {
									v380 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v404 = (!0u64);
										v380 = v404;
										break 'b53;
									} else {
										v407 = 1u64.wrapping_shl(v368 as u32).wrapping_sub(1u64);
										v380 = v407;
										break 'b53;
									}
								}
							}
							v382 = lo::<1, 2>(shr64(v369, (6u64 as u32) % 64));
							v384 = lo::<1, 2>(and_r(v369, splat64(63u64 as u64)));
							v385 = mul_r(splat(8u32 as u32), v382);
							v388 = ldg_u64_o((0u64.wrapping_add((v367 as u64))) as *const u8, ix_on(v17, v385), 1);
							v389 = add_r(v385, splat(8u32 as u32));
							v392 = ldg_u64_o((0u64.wrapping_add((v367 as u64))) as *const u8, ix_on(v17, v389), 1);
							v394 = shrv64(v388, and_r(lo::<1, 2>(cat_w(v384, R([vdupq_n_u32(0); 1]))), splat(63)));
							v395 = shl64(v392, (1u64 as u32) % 64);
							v402 = add64(splat64(v36 as u64), and_r(orr_r(v394, shlv64(v395, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v384), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v380 as u64)));
							v42 = v402;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `merge_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia44fa41c9dce0131(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: u32;
	let mut v178: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84, v85) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v146 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v146 as u64) as *mut u8, 176);
								v148 = (fp as u64).wrapping_add(34816);
								i26cf2f84b2f47a66(cx, fp.wrapping_add(46592), v115, v146, v142, v145, false);
								v150 = (fp as u64).wrapping_add(66560);
								core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
								v153 = (((v148.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v154 = bsl_r(v115, splat(v153 as u32), v84);
								v155 = v142.wrapping_add(4u64);
								v156 = (((v155 as u64)) as *const u32).read_unaligned();
								v157 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v115, v146, v156);
								v158 = v153;
								v159 = (fp as u64).wrapping_add(43776);
								ib6f89b729b1e0310(cx, fp.wrapping_add(46592), v115, v157, v158);
								v161 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 64);
								v164 = (((v159.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v165 = bsl_r(v115, splat(v164 as u32), v85);
								v166 = (((v155 as u64)) as *const u32).read_unaligned();
								v167 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v115, v146, v166);
								v168 = v164;
								(v171, v172, v173) = (v168, v154, v165);
								break 'b25;
							} else {
								(v171, v172, v173) = (v45, v84, v85);
								break 'b25;
							}
						}
						v175 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v171 as u32)))[first(&v62) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v62, v92, v175);
						if v63 {
							v178 = v83.wrapping_add(1u32);
							if v63 {
								if ((v178 < v48)) {
									(v83, v84, v85) = (v178, v172, v173);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia45114115cbb5b48(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = id5260fb24ca66283(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia45dd24296cfa4fd(cx: Cx) {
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
	i3605ef1166ac6c32(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4678768bc8b5226(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v163: R<2>;
	let mut v167: u64;
	let mut v157: R<1>;
	let mut v171: R<1>;
	let mut v172: u32;
	let mut v174: R<1>;
	let mut v176: u64;
	let mut v177: R<1>;
	let mut v183: u32;
	let mut v187: R<1>;
	let mut v189: u32;
	let mut v192: i64;
	let mut v195: i32;
	let mut v199: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(208u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = ie4f6a8738f4bdd35(cx, fp.wrapping_add(19456), v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64_o(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<1, 2>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32_o(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 1]))), v36);
				v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32_o(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32_o(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v94 = lda_u32_o(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 1]))), v86);
				v99 = bsl_r(v86, (lo::<1, 2>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32_o(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 15] as u64);
			v109 = (words1(v67)[first(&v72) & 15] as u32);
			v110 = (words1(v69)[first(&v72) & 15] as u32);
			i448c876dd0069b07(cx, fp.wrapping_add(19456), v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				if4da59fd5760bac9(cx, fp.wrapping_add(19456), v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v139 = (l64(v68)[first(&v127) & 15] as u64);
						v140 = (words1(v67)[first(&v127) & 15] as u32);
						v141 = (words1(v69)[first(&v127) & 15] as u32);
						v142 = i3c267ffb610cb477(cx, fp.wrapping_add(21504), v127, v31, v139, v140, v141, true);
						v143 = ceq_r(v142, R([vdupq_n_u32(0); 1]));
						v144 = v143;
						v145 = and_r(v127, v144);
						v146 = any(&v145);
						if v146 {
							if4da59fd5760bac9(cx, fp.wrapping_add(21504), v145, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v157 = bsl_r(v127, v143, v70);
					v149 = v157;
					break 'b19;
				} else {
					v149 = v70;
					break 'b19;
				}
			}
			v150 = v149;
			v151 = and_r(v123, v150);
			v152 = any(&v151);
			if v152 {
				if4da59fd5760bac9(cx, fp.wrapping_add(19456), v151, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((fp as u64).wrapping_add(10496), 248);
		v133 = (l64(a0)[first(&v6) & 15] as u64);
		v135 = eq64(a0, splat64(v133 as u64));
		v136 = bic_r(v6, v135);
		v137 = any(&v136);
		if v137 {
			id555827a01f262f6(cx, fp.wrapping_add(19456), v6, a0, splat64(a1 as u64));
			v163 = fla((fp as u64).wrapping_add(36864), 248);
			cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(36864), &v6, 248);
			break 'b25;
		} else {
			i4941e9712cd5bb4f(cx, fp.wrapping_add(19456), v6, v133, a1);
			v167 = (fp as u64).wrapping_add(36864);
			cpy(at((fp as u64).wrapping_add(10496), iota(0), 248), [(v167 as u64); 16], &v6, 248);
			break 'b25;
		}
	}
	'b28: {
		i7dfb34275900d51f(cx, fp.wrapping_add(19456), v6, v31, v132, a3, a4, a5, a6);
		v171 = lda_u32(v32, v6);
		v172 = (words1(v171)[first(&v6) & 15] as u32);
		ic88ac1bbc10a05d2(cx, fp.wrapping_add(19456), v6, v31, a0, v172, a1, v120, a3, a4, a5, a6);
		v174 = if21402c23de574fb(cx, fp.wrapping_add(19456), v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v176 = a7.wrapping_add(0u64);
			v177 = i2f225670a87e8256(cx, fp.wrapping_add(19456), v123, a8, 1u32, v174, 8u32);
			(((v176 as u64)) as *mut u32).write_unaligned((words1(v177)[last(&v123)] as u32));
			break 'b28;
		} else {
			break 'b28;
		}
	}
	v183 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v183 == 4294967295u32)) {
		return ;
	} else {
		v187 = if21402c23de574fb(cx, fp.wrapping_add(19456), v6, v31, a1, v183, a4, a5, a6);
		if v124 {
			v189 = v117.wrapping_add(216u32);
			v192 = (((v189 & ((!0u32)))) as i64);
			v195 = (((a1.wrapping_add(((v189 as u64))) as u64)) as *const i32).read_unaligned();
			v199 = (v192.wrapping_add((((v195 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i9b21ccbe9bec2795(cx, fp.wrapping_add(19456), v123, a1, v199.wrapping_add(8u32.wrapping_mul(a3)), splat(v183 as u32), v174, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4ac80ca99537458(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i1b05e6b88a41590e(cx, fp.wrapping_add(2560), v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = i8f2c6c314768cc1d(cx, fp.wrapping_add(2560), v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i1b05e6b88a41590e(cx, fp.wrapping_add(2560), v35, a0, splat(0u32 as u32));
				v39 = i8f2c6c314768cc1d(cx, fp.wrapping_add(2560), v35, v38, a1);
				v41 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(2560), v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(2560), v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = if9f38d028a170784(cx, fp.wrapping_add(0), v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia4ac87f485e4d0e6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v14: R<2>;
	let mut v25: u8;
	let mut v26: u64;
	let mut v31: R<2>;
	let mut v34: u32;
	v1 = k;
	(v9, v10, v11) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v12 = any(&v9);
			if v12 {
				v17 = clt_r(splat(v10 as u32), a1);
				v18 = and_r(v9, v17);
				v19 = any(&v18);
				if v19 {
					v25 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
					v26 = (v25 as u64);
					v31 = bsl_w(v18, orr_r(v11, splat64(v26.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32) as u64)), v11);
					if v19 {
						v34 = v10.wrapping_add(1u32);
						(v9, v10, v11) = (v18, v34, v31);
						continue 'l1;
					} else {
						v14 = v31;
						break 'b6;
					}
				} else {
					v14 = v11;
					break 'b6;
				}
			} else {
				v14 = v11;
				break 'b6;
			}
		}
		return v14;
	}
}

