//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `po_close`, called.
pub(super) unsafe extern "C" fn id11e4fd1be07b9e0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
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
							v59 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(10240), 4);
									v194 = (fp as u64).wrapping_add(10240);
									v73 = { let c0: R<2> = splat(v29 as u32); id345977bd4975d7c(cx, fp.wrapping_add(14336), v67[0], v67[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v71[0], v71[1], v71[2], v71[3], v194) };
									v74 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										v90 = { let c0: R<2> = splat(v29 as u32); i14b20f9accd0491b(cx, fp.wrapping_add(14336), v77[0], v77[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v89[0], v89[1], v89[2], v89[3]) };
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
										v103 = fla((fp as u64).wrapping_add(10496), 4);
										v197 = (fp as u64).wrapping_add(10496);
										v104 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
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
											{ let c0: R<2> = splat(v29 as u32); i1a64a50c3b75e362(cx, fp.wrapping_add(14336), v100[0], v100[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], v104[0], v104[1], v104[2], v104[3]) };
											v119 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										} else {
											ib42fe31e2d858187(cx, fp.wrapping_add(14336), v100[0], v100[1], v106, v110, v29, v104[0], v104[1], v104[2], v104[3]);
											v123 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										}
									}
									cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(12032), &v100, 48);
									v128 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v130 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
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
											v142 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v143 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v144 = i546b52cab3865aa0(cx, fp.wrapping_add(14336), v139[0], v139[1], v197, v142[0], v142[1], v142[2], v142[3], v143[0], v143[1], v143[2], v143[3]);
											{ let v: R<4> = v144; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v139, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v139, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v146 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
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
												v165 = { let c0: R<4> = shr64(v162, (16u64 as u32) % 64); i4ff0ee04162d288b(cx, fp.wrapping_add(15872), v155[0], v155[1], c0[0], c0[1], c0[2], c0[3], v163[0], v163[1], v163[2], v163[3]) };
												v166 = bsl_w(v155, v165, v153);
												v169 = v166;
												break 'b27;
											} else {
												v169 = v153;
												break 'b27;
											}
										}
										{ let v: R<4> = v169; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v139, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v139, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v171 = 1u64.wrapping_shl(v60 as u32);
										v172 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										{ let v: R<4> = orr_r(v172, splat64(v171 as u64)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v139, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v139, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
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

/// `po_entry`, called.
pub(super) unsafe extern "C" fn id1231f88f4d1deb6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v52: R<2>;
	let mut v57: bool;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v59: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v95: u32;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	'b4: {
		v1 = k;
		v118 = fla((fp as u64).wrapping_add(0), 4);
		v119 = (fp as u64).wrapping_add(0);
		v120 = a3.wrapping_sub(v119);
		v121 = add64(v118, splat64(v120 as u64));
		v122 = fla((fp as u64).wrapping_add(0), 4);
		v123 = (fp as u64).wrapping_add(0);
		v124 = a4.wrapping_sub(v123);
		v125 = add64(v122, splat64(v124 as u64));
		v21 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
		v22 = add64(a1, splat64(24u64 as u64));
		v23 = lda_u64(v22, v1);
		v24 = add64(a1, splat64(32u64 as u64));
		v25 = lda_u64(v24, v1);
		v26 = if3526f3c16b493d4(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v23[0], v23[1], v23[2], v23[3], v25[0], v25[1], v25[2], v25[3], a2[0], a2[1]);
		v27 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v21[0], v21[1], v26[0], v26[1], c0[0], c0[1]) };
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v120 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v120 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v124 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v124 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v30 = lda_u64(a1, v1);
		v31 = lda_u64(a1, v1);
		v32 = lda_u64(v22, v1);
		v33 = lda_u64(v24, v1);
		v34 = lda_u64(v22, v1);
		v35 = lda_u64(v24, v1);
		v36 = if3526f3c16b493d4(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v34[0], v34[1], v34[2], v34[3], v35[0], v35[1], v35[2], v35[3], a2[0], a2[1]);
		v37 = i095c2a839d25042c(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v31[0], v31[1], v31[2], v31[3], v32[0], v32[1], v32[2], v32[3], v33[0], v33[1], v33[2], v33[3], v36[0], v36[1]);
		v38 = i6e568d29ed083069(cx, fp.wrapping_add(11776), v1[0], v1[1], v30[0], v30[1], v30[2], v30[3], v27[0], v27[1], v27[2], v27[3], v37[0], v37[1]);
		v40 = cne_r(v38, splat(4294967295u32 as u32));
		v41 = and_r(v1, v40);
		v42 = bic_r(v1, v41);
		v43 = any(&v42);
		if v43 {
			v45 = lo::<2, 4>(v27);
			v46 = add64(a1, splat64(8u64 as u64));
			v47 = lda_u64(v46, v42);
			v49 = lda_u32_o(add64(v47, splat64(320u64 as u64)), v42);
			(v54, v55, v56) = (v42, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v57 = any(&v54);
					if v57 {
						v67 = clt_r(splat(v55 as u32), v49);
						v70 = and_r(v67, ceq_r(v56, splat(4294967295u32 as u32)));
						v71 = and_r(v54, v70);
						v72 = any(&v71);
						if v72 {
							v75 = cne_r(v45, splat(0u32 as u32));
							v76 = v75;
							v77 = and_r(v71, v76);
							v78 = lda_u64(v46, v77);
							v85 = lda_u32(add64(v78, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v55).wrapping_add(0u32))) as u64)) as u64)), v77);
							v88 = and_r(v75, ceq_r(v85, v45));
							v89 = and_r(v71, v88);
							v90 = bsl_r(v89, splat(v55 as u32), v56);
							v91 = bic_r(v71, v41);
							v92 = any(&v91);
							if v92 {
								v95 = v55.wrapping_add(1u32);
								(v54, v55, v56) = (v91, v95, v90);
								continue 'l3;
							} else {
								v59 = v90;
								break 'b9;
							}
						} else {
							v59 = v56;
							break 'b9;
						}
					} else {
						v59 = v56;
						break 'b9;
					}
				}
				v61 = ceq_r(v59, splat(4294967295u32 as u32));
				v62 = and_r(v42, v61);
				v63 = orr_r(v41, v62);
				v64 = bic_r(v42, v63);
				v65 = any(&v64);
				if v65 {
					v98 = lda_u64(v46, v64);
					v99 = mul_r(splat(8u32 as u32), v59);
					v105 = lda_u32_o(add64(v98, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v99, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v64);
					{ let v = v105; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v124 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v64, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v124 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v107 = lda_u64(v46, v64);
					v113 = lda_u32_o(add64(v107, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v99, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v64);
					{ let v = v113; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v120 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v64, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v120 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v115 = bsl_r(v64, v59, splat(4294967295u32 as u32));
					v52 = v115;
					break 'b4;
				} else {
					v52 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v52;
}

/// `merge_encruns_items`'s chunk of every lane.
pub(super) unsafe fn id147cf0e04fccbd1(cx: Cx) {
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
	i0fa8c673fb5f62d3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_places_inner`, called.
pub(super) unsafe extern "C" fn id1633160d2f6ebfb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v214: R<4>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(128000), v6[0], v6[1]);
	v59 = (fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(128000), v6[0], v6[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(128000), v6[0], v6[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = fla((fp as u64).wrapping_add(26880), 216);
					ia8daa9736cbd5d7b(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v70, v73, false);
					v111 = fla((fp as u64).wrapping_add(147968), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(147968), &v105, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v105, 216);
					v115 = ld_u64(((fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ifb64803d849ff25c(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v120);
					v122 = fla((fp as u64).wrapping_add(35840), 64);
					i680594ae854a1e67(cx, fp.wrapping_add(128000), v105[0], v105[1], v121, v117[0], v117[1]);
					v124 = fla((fp as u64).wrapping_add(131072), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(131072), &v105, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v105, 64);
					v128 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v129);
					v131 = fla((fp as u64).wrapping_add(38144), 104);
					v133 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = ifb64803d849ff25c(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v133);
					v135 = fla((fp as u64).wrapping_add(128000), 64);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v137 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v139 = lda_u32_o(add64(v137, splat64(4u64 as u64)), v105);
					v140 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v134 as u64); i0bbe45c827781826(cx, fp.wrapping_add(128000), v105[0], v105[1], c0[0], c0[1], c0[2], c0[3], v108[0], v108[1], v108[2], v108[3], v139[0], v139[1]) };
					v142 = fla((fp as u64).wrapping_add(154112), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(154112), &v105, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v105, 104);
					v146 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v148 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v150 = lda_u32_o(add64(v128, splat64(36u64 as u64)), v105);
					v152 = cne_r(v150, splat(0u32 as u32));
					v153 = bic_r(v105, v152);
					v154 = bsl_r(v153, v146, v148);
					v155 = i0a29032f14c1f890(cx, fp.wrapping_add(128000), v105[0], v105[1], v115[0], v115[1], v115[2], v115[3]);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v157 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v159 = lda_u32_o(add64(v157, splat64(4u64 as u64)), v105);
					v162 = clt_r(v96, mul_r(v155, v159));
					v163 = and_r(v105, v162);
					v164 = any(&v163);
					if v164 {
						v167 = fla((fp as u64).wrapping_add(45056), 480);
						{ let c0: R<4> = splat64(v130 as u64); i3d64503c4d881625(cx, fp.wrapping_add(128000), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
						v169 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(165376), &v163, 480);
						{ let c0: R<4> = splat64(v130 as u64); iebd5dcd57ce60dd2(cx, fp.wrapping_add(128000), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v167[0], v167[1], v167[2], v167[3], v96[0], v96[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v175 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v177 = lda_u32_o(add64(v175, splat64(0u64 as u64)), v105);
					v179 = clt_r(v96, v177);
					v180 = and_r(v105, v179);
					v181 = any(&v180);
					if v181 {
						{ let c0: R<4> = splat64(v130 as u64); i5f18c1358da9bcb5(cx, fp.wrapping_add(128000), v180[0], v180[1], v108[0], v108[1], v108[2], v108[3], v118[0], v118[1], v118[2], v118[3], c0[0], c0[1], c0[2], c0[3], v96[0], v96[1]) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v186 = fla((fp as u64).wrapping_add(60416), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
					v188 = fla((fp as u64).wrapping_add(143872), 216);
					cpyb((fp as u64).wrapping_add(60416), (fp as u64).wrapping_add(143872), &v105, 216);
					v190 = ld_u32(((fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
					v191 = fla((fp as u64).wrapping_add(67328), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
					cpyb((fp as u64).wrapping_add(67328), (fp as u64).wrapping_add(143872), &v105, 216);
					v195 = ld_u32(((fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v196 = add_r(v190, v195);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v198 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v200 = lda_u32_o(add64(v198, splat64(4u64 as u64)), v105);
					v203 = clt_r(v96, mul_r(v196, v200));
					v204 = and_r(v105, v203);
					v205 = any(&v204);
					if v205 {
						v207 = fla((fp as u64).wrapping_add(74240), 480);
						{ let c0: R<4> = splat64(v130 as u64); i3d64503c4d881625(cx, fp.wrapping_add(128000), v204[0], v204[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
						v209 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(74240), (fp as u64).wrapping_add(165376), &v204, 480);
						{ let c0: R<4> = splat64(v130 as u64); i213d590e06db1862(cx, fp.wrapping_add(128000), v204[0], v204[1], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v207[0], v207[1], v207[2], v207[3], v154[0], v154[1], v96[0], v96[1]) };
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v214 = fla((fp as u64).wrapping_add(89600), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
				cpyb((fp as u64).wrapping_add(89600), (fp as u64).wrapping_add(143872), &v105, 216);
				v217 = ld_u32(((fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
				v218 = fla((fp as u64).wrapping_add(96512), 480);
				{ let c0: R<4> = splat64(v130 as u64); i3d64503c4d881625(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
				v220 = fla((fp as u64).wrapping_add(165376), 480);
				cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(165376), &v105, 480);
				v223 = ld_u32(((fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v227 = clt_r(v96, mul_r(v217, add_r(v223, splat(1u32 as u32))));
				v228 = and_r(v105, v227);
				v229 = any(&v228);
				if v229 {
					v231 = fla((fp as u64).wrapping_add(111872), 480);
					{ let c0: R<4> = splat64(v130 as u64); i3d64503c4d881625(cx, fp.wrapping_add(128000), v228[0], v228[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
					cpyb((fp as u64).wrapping_add(111872), (fp as u64).wrapping_add(165376), &v228, 480);
					{ let c0: R<4> = splat64(v130 as u64); i82b0ae3325bfb814(cx, fp.wrapping_add(128000), v228[0], v228[1], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v231[0], v231[1], v231[2], v231[3], v154[0], v154[1], v96[0], v96[1]) };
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

/// `wv_map_set`, called.
pub(super) unsafe extern "C" fn id164b82565d42adb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64_o(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32_o(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i80e85392a2f2b15c(cx, fp.wrapping_add(11264), v2[0], v2[1], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1]);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let mut b = bits(&v45); let mut o = [0; 8]; if b != 0 { let a = l64(v43);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = icad8bc60728fa168(cx, fp.wrapping_add(11264), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a4[0], a4[1], v50[0], v50[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1]);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let mut b = bits(&v68); if b != 0 { let a = l64(v43); let xs = words2(a8);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
					continue 'l1;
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

/// `refs_header`'s chunk of every lane.
pub(super) unsafe fn id1675e772cce0b81(cx: Cx) {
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
	i285cb4b6b1f18964(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_head_claim_inner`, called.
pub(super) unsafe extern "C" fn id19ab265b144f8c6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v66: bool;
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
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: u32;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v326: u64;
	let mut v329: R<2>;
	let mut v331: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v337: bool;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v250: u32;
	let mut v252: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: u32;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<2>;
	let mut v266: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v362: u64;
	let mut v365: R<2>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v371: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v504: u32;
	let mut v508: R<2>;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v291: u32;
	let mut v312: u32;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v402: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v416: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v419: u64;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v417: bool;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v483: u64;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v502: R<2>;
	let mut v443: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v448: u64;
	let mut v449: u32;
	let mut v450: R<2>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v457: R<2>;
	let mut v459: R<4>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v66 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(33792), v17[0], v17[1]);
	v79 = (fp as u64).wrapping_add(50688);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i21caf6f2fed31640(cx, fp.wrapping_add(33792), v17[0], v17[1], a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = i7ae4700ab417ae6a(cx, fp.wrapping_add(33792), v17[0], v17[1], v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v103 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v104 = (v103 != 0u32);
			if v104 {
				v111 = v104;
				break 'b5;
			} else {
				v108 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v109 = (v108 != 0u32);
				v111 = v109;
				break 'b5;
			}
		}
		if v111 {
			return ;
		} else {
			v116 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v121 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v17, v123);
			v125 = bic_r(v17, v124);
			v126 = any(&v125);
			if v126 {
				v129 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v129);
				v132 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v132);
				v135 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v135);
				v138 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v138);
				v141 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v141);
				v144 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v144);
				v146 = v142.wrapping_add(324u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v116), splat(3u32 as u32))));
				v154 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v125, v151), 1);
				v157 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v154.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v158 = and_r(v125, v157);
				v159 = orr_r(v124, v158);
				v160 = bic_r(v125, v159);
				v161 = any(&v160);
				if v161 {
					'b16: {
						v164 = (((v93 as u64)) as *const u32).read_unaligned();
						v166 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = i366067f2b175f516(cx, fp.wrapping_add(33792), v160[0], v160[1], v130, v139, v142, v116[0], v116[1], v164);
						v168 = (((v146 as u64)) as *const u32).read_unaligned();
						v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v168 as u32), v116), splat(0u32 as u32))));
						v175 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v172), 1);
						v176 = ibabb753c96cf243a(cx, fp.wrapping_add(33792), v160[0], v160[1], v130, v175[0], v175[1], v164);
						v177 = v145.wrapping_add(320u64);
						v178 = (((v177 as u64)) as *const u32).read_unaligned();
						v179 = v178.wrapping_sub(1u32);
						v180 = (fp as u64).wrapping_add(22784);
						v182 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v183 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v160[0], v160[1], v76, v182);
						v185 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v186 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v160[0], v160[1], v76, v185);
						v188 = (((v90.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v189 = ifb64803d849ff25c(cx, fp.wrapping_add(33792), v160[0], v160[1], v76, v188);
						v190 = (fp as u64).wrapping_add(24576);
						i18dec6e21a19207b(cx, fp.wrapping_add(33792), v160[0], v160[1], v90, v183, v186, 5u32, v166, 2u32, v189);
						v192 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v192 as u64) as *const u8, (v190 as u64) as *mut u8, 56);
						core::ptr::copy((v190 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v196 = (((v190.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v197 = (((v146 as u64)) as *const u32).read_unaligned();
						v201 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v197 as u32), v116), splat(2u32 as u32))));
						v204 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v201), 1);
						v205 = v204;
						v206 = icab26b8cceb221d7(cx, fp.wrapping_add(33792), v160[0], v160[1], v130, v139, v142, v116[0], v116[1], v164);
						v207 = cne_r(v206, splat(4294967295u32 as u32));
						v208 = i3d85292e15652154(cx, fp.wrapping_add(33792), v160[0], v160[1], v130, v139, v142, v116[0], v116[1], v164, v166);
						v209 = i0f200a750c77983d(cx, fp.wrapping_add(33792), v160[0], v160[1], v76, v130, v133, v136, v139, v180, v142, v116[0], v116[1], v176[0], v176[1], v208[0], v208[1]);
						v210 = and_r(v209, splat(v179 as u32));
						if v161 {
							if ((0u32 <= v179)) {
								(v213, v214, v215, v216, v217) = (v160, v210, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v218 = v145.wrapping_add(384u64);
										v219 = mul_r(splat(16u32 as u32), v214);
										v221 = add64(splat64(v218 as u64), cat_w(v219, R([vdupq_n_u32(0); 2])));
										v222 = { let mut b = bits(&v213); let mut o = [0; 8]; if b != 0 { let _ix = words2(v219); let _ab: u64 = 0u64.wrapping_add((v218 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v224 = ceq_r(v222, splat(0u32 as u32));
										v225 = and_r(v213, v224);
										v226 = any(&v225);
										if v226 {
											v237 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let _ix = words2(v219); let _ab: u64 = 0u64.wrapping_add((v218 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v116, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v238 = bsl_r(v225, v237, v222);
											v241 = v238;
											break 'b24;
										} else {
											v241 = v222;
											break 'b24;
										}
									}
									'b31: {
										v243 = ceq_r(v241, splat(0u32 as u32));
										v244 = and_r(v213, v243);
										v245 = any(&v244);
										if v245 {
											v247 = bsl_r(v244, splat(if true { u32::MAX } else { 0 }), v215);
											v248 = (((v177 as u64)) as *const u32).read_unaligned();
											v250 = 384u32.wrapping_add(16u32.wrapping_mul(v248));
											v252 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v253 = 8u32.wrapping_mul(v252);
											v255 = add_r(splat(v250 as u32), mul_r(splat(v253 as u32), v214));
											(v264, v265) = (v244, 0u32);
											'l30: loop {
												'b44: {
													v266 = any(&v264);
													if v266 {
														v271 = add_r(v176, splat(8u32 as u32));
														v274 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v264, v271), 1);
														v276 = clt_r(splat(v265 as u32), v274);
														v277 = and_r(v264, v276);
														v278 = any(&v277);
														if v278 {
															v281 = 8u32.wrapping_mul(v265);
															v282 = add_r(v255, splat(v281 as u32));
															v284 = add64(splat64(v145 as u64), cat_w(v282, R([vdupq_n_u32(0); 2])));
															v285 = ie2a2168753c1674b(cx, fp.wrapping_add(33792), v277[0], v277[1], v76, v130, v133, v136, v139, v180, v142, v116[0], v116[1], v176[0], v176[1], v265);
															{ let i = words2(v282); stj_u64(v277, v285, |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v287 = bic_r(v277, v159);
															v288 = any(&v287);
															if v288 {
																v291 = v265.wrapping_add(1u32);
																(v264, v265) = (v287, v291);
																continue 'l30;
															} else {
																break 'b44;
															}
														} else {
															break 'b44;
														}
													} else {
														break 'b44;
													}
												}
												v268 = bic_r(v244, v159);
												v269 = orr_r(v216, v268);
												(v258, v259) = (v269, v247);
												break 'b31;
											}
										} else {
											(v258, v259) = (v216, v215);
											break 'b31;
										}
									}
									'b45: {
										v260 = bic_r(v213, v258);
										v261 = bic_r(v260, v159);
										v262 = any(&v261);
										if v262 {
											v295 = { let c0: R<2> = sub_r(v241, splat(1u32 as u32)); ie6fd441a63b94ca9(cx, fp.wrapping_add(33792), v261[0], v261[1], v76, v130, v133, v136, v139, v180, v142, v116[0], v116[1], v176[0], v176[1], v208[0], v208[1], c0[0], c0[1], v164, v166) };
											v296 = v295;
											v297 = and_r(v261, v296);
											v298 = orr_r(v258, v297);
											v299 = bic_r(v261, v298);
											v300 = bic_r(v299, v159);
											v303 = bsl_r(v300, and_r(add_r(v214, splat(1u32 as u32)), splat(v179 as u32)), v214);
											(v306, v307) = (v298, v303);
											break 'b45;
										} else {
											(v306, v307) = (v258, v214);
											break 'b45;
										}
									}
									v308 = bic_r(v213, v306);
									v309 = bic_r(v308, v159);
									v310 = any(&v309);
									if v310 {
										v312 = v217.wrapping_add(1u32);
										if v310 {
											if ((v312 <= v179)) {
												(v213, v214, v215, v216, v217) = (v309, v307, v259, v306, v312);
												continue 'l17;
											} else {
												(v228, v229) = (v307, v259);
												break 'b16;
											}
										} else {
											(v228, v229) = (v307, v259);
											break 'b16;
										}
									} else {
										(v228, v229) = (v307, v259);
										break 'b16;
									}
								}
							} else {
								(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v161 {
						'b25: {
							v320 = v207;
							v321 = and_r(v160, v320);
							v322 = bic_r(v160, v320);
							v323 = any(&v321);
							if v323 {
								v326 = v145.wrapping_add(384u64);
								v329 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(1u32 as u32)));
								v331 = add64(splat64(v326 as u64), cat_w(v329, R([vdupq_n_u32(0); 2])));
								{ let mut b = bits(&v321); if b != 0 { let _ix = words2(v329); let _ab: u64 = 0u64.wrapping_add((v326 as u64)); let xs = words2(v205);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
								v336 = v229;
								break 'b25;
							} else {
								v336 = splat(if v66 { u32::MAX } else { 0 });
								break 'b25;
							}
						}
						'b34: {
							v337 = any(&v322);
							if v337 {
								'b39: {
									v339 = and_r(v208, splat(2147483647u32 as u32));
									v341 = add_r(splat(v166.wrapping_mul(8u32) as u32), v339);
									v343 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v346 = add_r(add_r(splat(v343 as u32), mul_r(splat(128u32 as u32), v341)), splat(8u32 as u32));
									v349 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v322, v346), 1);
									v350 = cne_r(v349, splat(0u32 as u32));
									v351 = v350;
									v352 = and_r(v322, v351);
									v353 = any(&v352);
									if v353 {
										v362 = v145.wrapping_add(384u64);
										v365 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(2u32 as u32)));
										v367 = add64(splat64(v362 as u64), cat_w(v365, R([vdupq_n_u32(0); 2])));
										v368 = idd4fe0064f9166b1(cx, fp.wrapping_add(33792), v352[0], v352[1], v76, v130, v139, v180, v142, v116[0], v116[1]);
										{ let mut b = bits(&v352); if b != 0 { let _ix = words2(v365); let _ab: u64 = 0u64.wrapping_add((v362 as u64)); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v368))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
										break 'b39;
									} else {
										break 'b39;
									}
								}
								v375 = ceq_r(v229, R([vdupq_n_u32(0); 2]));
								v376 = and_r(v322, v375);
								v377 = bic_r(v322, v375);
								v378 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v336);
								v379 = any(&v377);
								if v379 {
									'b58: {
										v383 = and_r(v350, splat(if ((v196 != 0u32)) { u32::MAX } else { 0 }));
										v384 = and_r(v377, v383);
										v385 = bic_r(v377, v383);
										v386 = any(&v384);
										if v386 {
											v389 = fla((fp as u64).wrapping_add(28416), 128);
											v390 = { let c0: R<4> = splat64(v76 as u64); let c1: R<4> = splat64(v130 as u64); let c2: R<4> = splat64(v133 as u64); let c3: R<4> = splat64(v136 as u64); let c4: R<4> = splat64(v139 as u64); let c5: R<4> = splat64(v180 as u64); let c6: R<4> = splat64(v142 as u64); i187b3a4bc47047fc(cx, fp.wrapping_add(33792), v384[0], v384[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], v116[0], v116[1], v176[0], v176[1], v389[0], v389[1], v389[2], v389[3]) };
											v391 = { let c0: R<4> = splat64(v76 as u64); let c1: R<4> = splat64(v139 as u64); let c2: R<4> = splat64(v180 as u64); ieba57c6d13200fd6(cx, fp.wrapping_add(33792), v384[0], v384[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], v339[0], v339[1], v389[0], v389[1], v389[2], v389[3], v390[0], v390[1]) };
											v393 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v394 = and_r(v384, v393);
											v395 = bic_r(v384, v393);
											v396 = ceq_r(v391, splat(0u32 as u32));
											v397 = bsl_r(v394, v396, v378);
											v398 = any(&v395);
											if v398 {
												'b67: {
													v404 = v396;
													v405 = and_r(v395, v404);
													v406 = bic_r(v395, v404);
													v407 = any(&v405);
													if v407 {
														'b70: {
															v410 = ceq_r(v167, splat(4294967295u32 as u32));
															v411 = v410;
															v412 = bic_r(v405, v411);
															v413 = any(&v412);
															if v413 {
																v419 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v76 as u64) as *const u8, (v419 as u64) as *mut u8, 176);
																v424 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(2u32 as u32))));
																v427 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v412, v424), 1);
																v428 = ib90b79fd5b159457(cx, fp.wrapping_add(41472), v412[0], v412[1], v419, v145, v228[0], v228[1], v390[0], v390[1], v427[0], v427[1]);
																v430 = bsl_r(v412, ceq_r(v428, splat(4294967295u32 as u32)), v410);
																v433 = v430;
																break 'b70;
															} else {
																v433 = v410;
																break 'b70;
															}
														}
														v434 = bsl_r(v405, v433, v397);
														v416 = v434;
														break 'b67;
													} else {
														v416 = v397;
														break 'b67;
													}
												}
												v417 = any(&v406);
												if v417 {
													'b76: {
														v437 = ceq_r(and_r(v391, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v438 = v437;
														v439 = and_r(v406, v438);
														v440 = any(&v439);
														if v440 {
															v443 = (fp as u64).wrapping_add(33792);
															core::ptr::copy((v76 as u64) as *const u8, (v443 as u64) as *mut u8, 176);
															v445 = (fp as u64).wrapping_add(39424);
															core::ptr::copy((v180 as u64) as *const u8, (v445 as u64) as *mut u8, 56);
															v447 = (((v445 as u64)) as *const u64).read_unaligned();
															v448 = (fp as u64).wrapping_add(39456);
															v449 = (((v448 as u64)) as *const u32).read_unaligned();
															v450 = add_r(splat(v449 as u32), v339);
															v454 = ldg_u32_o((0u64.wrapping_add((v447 as u64))) as *const u8, ix_on(v439, v450), 4);
															v455 = if29bf7ac1a461212(cx, fp.wrapping_add(41984), v439[0], v439[1], v443, v454[0], v454[1]);
															v457 = sub_r(and_r(v391, splat(268435455u32 as u32)), splat(1u32 as u32));
															v459 = lda_u64_o(add64(v455, splat64(600u64 as u64)), v439);
															v465 = lda_u32_o(add64(v455, add64(v459, cat_w(mul_r(splat(4u32 as u32), v457), R([vdupq_n_u32(0); 2])))), v439);
															v467 = bsl_r(v439, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v465.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v437);
															v470 = v467;
															break 'b76;
														} else {
															v470 = v437;
															break 'b76;
														}
													}
													v471 = bsl_r(v406, v470, v416);
													v401 = v471;
													break 'b58;
												} else {
													v401 = v416;
													break 'b58;
												}
											} else {
												v401 = v397;
												break 'b58;
											}
										} else {
											v401 = v378;
											break 'b58;
										}
									}
									v402 = any(&v385);
									if v402 {
										'b73: {
											v473 = ceq_r(v167, splat(4294967295u32 as u32));
											v474 = v473;
											v475 = bic_r(v385, v474);
											v476 = any(&v475);
											if v476 {
												v479 = add_r(v176, splat(8u32 as u32));
												v482 = ldg_u32_o((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v475, v479), 1);
												v483 = (fp as u64).wrapping_add(33792);
												core::ptr::copy((v76 as u64) as *const u8, (v483 as u64) as *mut u8, 176);
												v488 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(2u32 as u32))));
												v491 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v475, v488), 1);
												v492 = ib90b79fd5b159457(cx, fp.wrapping_add(41472), v475[0], v475[1], v483, v145, v228[0], v228[1], v482[0], v482[1], v491[0], v491[1]);
												v493 = cne_r(v492, splat(4294967295u32 as u32));
												v494 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
												v495 = and_r(v493, splat(1));
												v498 = bsl_r(v475, ceq_r(v495, and_r(v494, splat(1))), v473);
												v501 = v498;
												break 'b73;
											} else {
												v501 = v473;
												break 'b73;
											}
										}
										v502 = bsl_r(v385, v501, v401);
										v356 = v502;
										break 'b34;
									} else {
										v356 = v401;
										break 'b34;
									}
								} else {
									v356 = v378;
									break 'b34;
								}
							} else {
								v356 = v336;
								break 'b34;
							}
						}
						v358 = ceq_r(v356, R([vdupq_n_u32(0); 2]));
						v359 = and_r(v160, v358);
						v360 = any(&v359);
						if v360 {
							v504 = (((v146 as u64)) as *const u32).read_unaligned();
							v508 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v504 as u32), v116), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v142 as u64))) as *mut u8, v508, 1, v359, splat(1879048191u32 as u32));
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
		}
	}
}

/// `merge_sort_inner`, called.
pub(super) unsafe extern "C" fn id19fc8734269062e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(38912), v5[0], v5[1]);
	v53 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v5[0], v5[1], a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v5[0], v5[1], v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = fla((fp as u64).wrapping_add(26880), 216);
				ia8daa9736cbd5d7b(cx, fp.wrapping_add(38912), v99[0], v99[1], v50, v64, v67, false);
				v105 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v99, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v99, 216);
				v109 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v110 = v64.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v99[0], v99[1], v50, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				i680594ae854a1e67(cx, fp.wrapping_add(38912), v99[0], v99[1], v112, v109[0], v109[1]);
				v115 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v99, 64);
				v118 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v120 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v121 = (((v110 as u64)) as *const u32).read_unaligned();
				v122 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v99[0], v99[1], v50, v121);
				v123 = ib8a6472fc4f54e43(cx, fp.wrapping_add(38912), v99[0], v99[1], v102[0], v102[1], v102[2], v102[3], v109[0], v109[1], v90[0], v90[1]);
				sta_u32_o(add64(v118, cat_w(add_r(v120, mul_r(splat(4u32 as u32), v123)), R([vdupq_n_u32(0); 2]))), v99, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_size`, called.
pub(super) unsafe extern "C" fn id1a837e201567824(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = i301bcdf0e3fea4dc(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn id1be3d092f62a3b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: u64;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i4ba71533935a250c(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = 0u64;
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i4ba71533935a250c(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `runs_first`, called.
pub(super) unsafe extern "C" fn id1fbf54661db8b9f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let _ix = words2(v19); let _ab: u64 = 0u64.wrapping_add((v11 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `enc_slope`, called.
pub(super) unsafe extern "C" fn id2351c865546fdb5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v6: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v97: R<4>;
	let mut v100: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v122: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	'b3: {
		v6 = k;
		v17 = clt_r(a2, splat(2u32 as u32));
		v18 = and_r(v6, v17);
		v19 = bic_r(v6, v18);
		v20 = any(&v19);
		if v20 {
			v22 = fla((fp as u64).wrapping_add(768), 4);
			v23 = fla((fp as u64).wrapping_add(7424), 4);
			{ let v: R<4> = a1; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = fla((fp as u64).wrapping_add(7680), 4);
			{ let v: R<4> = sar64(a1, ((63i64 as i64) as u32) % 64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v29 = fla((fp as u64).wrapping_add(8192), 4);
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v31 = fla((fp as u64).wrapping_add(1792), 4);
			cpyw((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(8192), &v19, 16);
			{ let v: R<4> = a0; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = sar64(a0, ((63i64 as i64) as u32) % 64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v38 = fla((fp as u64).wrapping_add(2304), 4);
			cpyw((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(8192), &v19, 16);
			v40 = fla((fp as u64).wrapping_add(7168), 4);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(1792), &v19, 16);
			v42 = fla((fp as u64).wrapping_add(7680), 4);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(2304), &v19, 16);
			v44 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v45 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v46 = sub64(v44, v45);
			v47 = fla((fp as u64).wrapping_add(7424), 4);
			v48 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v49 = v48;
			v50 = fla((fp as u64).wrapping_add(7936), 4);
			v51 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v53 = sub64(v49, v51);
			v54 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v55 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v57 = lt64(v54, v55);
			v58 = bic_r(v19, v57);
			v62 = sub64(v53, cat_w(bsl_r(v58, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
			v63 = fla((fp as u64).wrapping_add(8704), 4);
			v64 = add64(v63, splat64(0u64 as u64));
			{ let v: R<4> = v46; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v66 = add64(v63, splat64(256u64 as u64));
			{ let v: R<4> = v62; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v68 = fla((fp as u64).wrapping_add(1280), 4);
			cpyw((fp as u64).wrapping_add(1280), (fp as u64).wrapping_add(8704), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(1280), &v19, 16);
			v72 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v73 = lt64s(v72, splat64((0i64 as i64) as u64));
			{ let v: R<4> = splat64(0u64 as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v19, 16);
			v77 = fla((fp as u64).wrapping_add(4096), 4);
			cpyw((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(8192), &v19, 16);
			cpyw((fp as u64).wrapping_add(7168), (fp as u64).wrapping_add(4096), &v19, 16);
			cpyw((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(768), &v19, 16);
			v81 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v82 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v83 = sub64(v81, v82);
			v84 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v85 = v84;
			v86 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v88 = sub64(v85, v86);
			v89 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v90 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v92 = lt64(v89, v90);
			v93 = bic_r(v19, v92);
			v97 = sub64(v88, cat_w(bsl_r(v93, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
			{ let v: R<4> = v83; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = v97; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8704).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v100 = fla((fp as u64).wrapping_add(3584), 4);
			cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(8704), &v19, 16);
			cpyw((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(3584), &v19, 16);
			v103 = fla((fp as u64).wrapping_add(7936), 4);
			cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v19, 16);
			v105 = v73;
			v106 = and_r(v19, v105);
			v107 = bic_r(v19, v105);
			v108 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v109 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v111 = bsl_w(v107, v109, v108);
			v112 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v113 = fla((fp as u64).wrapping_add(8192), 4);
			v114 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v115 = bsl_w(v107, v114, v112);
			v116 = fla((fp as u64).wrapping_add(9216), 4);
			v117 = v111;
			{ let v: R<4> = v117; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			{ let v: R<4> = v115; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v19, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9216).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v122 = fla((fp as u64).wrapping_add(3072), 4);
			cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v19, 16);
			cpyw((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3072), &v19, 16);
			v126 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v128 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v129 = shl64(v126, (16u64 as u32) % 64);
			v130 = shr64(v126, (48u64 as u32) % 64);
			v132 = shl64(bsl_w(v19, { let w0 = l64(v130); let w1 = l64(v128); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v134 = orr_r(v132, shr64(v129, (32u64 as u32) % 64));
			v135 = bsl_w(v19, { let w0 = l64(v134); let w1 = l64(v128); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4]));
			v137 = shl64(bsl_w(v19, { let w0 = l64(v134); let w1 = l64(v128); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), (32u64 as u32) % 64);
			v140 = orr_r(v137, and_r(v129, splat64(((4294967295u32 as u64)) as u64)));
			v141 = shl64(v135, (32u64 as u32) % 64);
			v143 = orr_r(v141, bsl_w(v19, { let w0 = l64(v140); let w1 = l64(v128); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
			v145 = sub64(splat64(0u64 as u64), v143);
			v148 = bsl_w(v19, bsl_w(v107, v143, v145), splat64((0i64 as i64) as u64));
			v151 = v148;
			break 'b3;
		} else {
			v151 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v151;
}

