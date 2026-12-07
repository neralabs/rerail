//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_bound`, called.
pub(super) unsafe extern "C" fn i32f058329307bde0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v20: u32;
	let mut v30: u64;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v130: R<4>;
	let mut v131: u32;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v155: u64;
	let mut v156: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v166: R<2>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v201: R<4>;
	let mut v231: u64;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v30 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v31 = fla((fp as u64).wrapping_add(48128), 280);
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = any(&v35);
		if v36 {
			v38 = (fp as u64).wrapping_add(48128);
			v39 = (fp as u64).wrapping_add(85504);
			{ let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a4 as u64); let c2: R<4> = splat64(a7 as u64); let c3: R<4> = splat64(a6 as u64); let c4: R<2> = splat(4294967295u32 as u32); let c5: R<2> = splat(4294967295u32 as u32); let c6: R<2> = splat(0u32 as u32); let c7: R<2> = splat(0u32 as u32); let c8: R<2> = splat(0u32 as u32); let c9: R<2> = splat(4294967295u32 as u32); id4a77e0eef2e5490(cx, fp.wrapping_add(66560), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c5[0], c5[1], c6[0], c6[1], c7[0], c7[1], c8[0], c8[1], c9[0], c9[1], v38.wrapping_sub(v39)) };
			break 'b3;
		} else {
			v43 = (fp as u64).wrapping_add(48128);
			v44 = (fp as u64).wrapping_add(85504);
			id0a79889cfb5e777(cx, fp.wrapping_add(66560), v3[0], v3[1], v32, a1, a4, a7, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v43.wrapping_sub(v44));
			break 'b3;
		}
	}
	'b6: {
		v48 = fla((fp as u64).wrapping_add(9728), 280);
		cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(48128), &v3, 280);
		v52 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v53 = ceq_r(v52, splat(6u32 as u32));
		v56 = orr_r(v53, ceq_r(v52, splat(8u32 as u32)));
		v57 = and_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			v60 = i992ac1d2530a5285(cx, fp.wrapping_add(39936), v57[0], v57[1], a0[0], a0[1], a0[2], a0[3], a1, a2[0], a2[1], a2[2], a2[3], a3, a4, a5, a6, a7, a8[0], a8[1], a9[0], a9[1], a10, 0u64, 0u32);
			(v63, v64) = (v57, v60);
			break 'b6;
		} else {
			(v63, v64) = (v15, splat(v20 as u32));
			break 'b6;
		}
	}
	'b11: {
		v65 = bic_r(v3, v63);
		v66 = any(&v65);
		if v66 {
			'b14: {
				v68 = a7.wrapping_add(324u64);
				v69 = (((v68 as u64)) as *const u32).read_unaligned();
				v73 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v69 as u32), a8), splat(0u32 as u32))));
				v76 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v65, v73), 1);
				v78 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v80 = add_r(splat(v78 as u32), mul_r(splat(4u32 as u32), v76));
				v83 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v65, v80), 1);
				v84 = add_r(v83, splat(20u32 as u32));
				v87 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v65, v84), 1);
				v89 = ceq_r(v87, splat(0u32 as u32));
				v90 = and_r(v65, v89);
				v91 = any(&v90);
				if v91 {
					v96 = ceq_r(v52, splat(3u32 as u32));
					v99 = orr_r(v96, ceq_r(v52, splat(4u32 as u32)));
					v100 = and_r(v90, v99);
					v101 = bsl_r(v100, splat(1u32 as u32), v64);
					v102 = orr_r(v63, v100);
					v103 = bic_r(v90, v102);
					v104 = any(&v103);
					if v104 {
						'b19: {
							v112 = cne_r(v52, splat(1u32 as u32));
							v115 = and_r(v112, cne_r(v52, splat(2u32 as u32)));
							v116 = and_r(v103, v115);
							v117 = any(&v116);
							if v117 {
								v120 = i992ac1d2530a5285(cx, fp.wrapping_add(39936), v116[0], v116[1], a0[0], a0[1], a0[2], a0[3], a1, a2[0], a2[1], a2[2], a2[3], a3, a4, a5, a6, a7, a8[0], a8[1], a9[0], a9[1], a10, 0u64, 0u32);
								v121 = bsl_r(v116, v120, v101);
								v122 = orr_r(v102, v116);
								(v125, v126) = (v122, v121);
								break 'b19;
							} else {
								(v125, v126) = (v102, v101);
								break 'b19;
							}
						}
						v127 = bic_r(v103, v125);
						v128 = any(&v127);
						if v128 {
							'b29: {
								v130 = fla((fp as u64).wrapping_add(27904), 4);
								v131 = (((v68 as u64)) as *const u32).read_unaligned();
								v135 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v131 as u32), a8), splat(1u32 as u32))));
								v138 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v127, v135), 1);
								{ let v = v138; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v140 = fla((fp as u64).wrapping_add(28160), 176);
								v141 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v142 = fla((fp as u64).wrapping_add(33792), 176);
								v143 = (l64(a0)[first(&v127) & 7] as u64);
								v145 = eq64(a0, splat64(v143 as u64));
								v146 = bic_r(v127, v145);
								v147 = (l64(a2)[first(&v127) & 7] as u64);
								v149 = eq64(a2, splat64(v147 as u64));
								v150 = bic_r(v127, v149);
								v151 = orr_r(v146, v150);
								v152 = any(&v151);
								if v152 {
									v155 = (fp as u64).wrapping_add(33792);
									v156 = (fp as u64).wrapping_add(57856);
									{ let c0: R<4> = splat64(a3 as u64); let c1: R<4> = splat64(v30 as u64); i211e4e83fa8f371f(cx, fp.wrapping_add(39936), v127[0], v127[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v141[0], v141[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v155.wrapping_sub(v156)) };
									break 'b29;
								} else {
									v160 = (fp as u64).wrapping_add(33792);
									v161 = (fp as u64).wrapping_add(57856);
									iab1e514a895bba4d(cx, fp.wrapping_add(39936), v127[0], v127[1], v143, v147, v141[0], v141[1], a3, v30, v160.wrapping_sub(v161));
									break 'b29;
								}
							}
							cpyb((fp as u64).wrapping_add(28160), (fp as u64).wrapping_add(33792), &v127, 176);
							v166 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v173 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v166), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v127);
							v175 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a7 as u64); i6171fa4a27f006c1(cx, fp.wrapping_add(39936), v127[0], v127[1], c0[0], c0[1], c0[2], c0[3], v140[0], v140[1], v140[2], v140[3], v173[0], v173[1], v173[2], v173[3], c1[0], c1[1], c1[2], c1[3], a8[0], a8[1], a9[0], a9[1]) };
							v176 = bsl_r(v127, v175, v126);
							v177 = orr_r(v125, v127);
							(v107, v108) = (v177, v176);
							break 'b14;
						} else {
							(v107, v108) = (v125, v126);
							break 'b14;
						}
					} else {
						(v107, v108) = (v102, v101);
						break 'b14;
					}
				} else {
					(v107, v108) = (v63, v64);
					break 'b14;
				}
			}
			v109 = bic_r(v65, v107);
			v110 = any(&v109);
			if v110 {
				'b24: {
					v180 = ceq_r(v52, splat(1u32 as u32));
					v181 = and_r(v109, v180);
					v182 = any(&v181);
					if v182 {
						v185 = i456adc98e825f4a5(cx, fp.wrapping_add(39936), v181[0], v181[1], v48[0], v48[1], v48[2], v48[3], a8[0], a8[1], a9[0], a9[1]);
						v186 = bsl_r(v181, v185, v108);
						v187 = orr_r(v107, v181);
						(v190, v191) = (v187, v186);
						break 'b24;
					} else {
						(v190, v191) = (v107, v108);
						break 'b24;
					}
				}
				v192 = bic_r(v109, v190);
				v193 = any(&v192);
				if v193 {
					'b32: {
						v196 = ceq_r(v52, splat(2u32 as u32));
						v197 = and_r(v192, v196);
						v198 = any(&v197);
						if v198 {
							v201 = fla((fp as u64).wrapping_add(27904), 4);
							v231 = (fp as u64).wrapping_add(27904);
							{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v197, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v203 = fla((fp as u64).wrapping_add(28160), 4);
							{ let p = ((fp as u64).wrapping_add(28160)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v197.0[r], v.0[r], o)); } }
							v205 = i5d02f4294d783ea4(cx, fp.wrapping_add(39936), v197[0], v197[1], v48[0], v48[1], v48[2], v48[3], a8[0], a8[1], a9[0], a9[1], v231, v203[0], v203[1], v203[2], v203[3]);
							v206 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(27904)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v207 = bsl_r(v197, v206, v191);
							v208 = orr_r(v190, v197);
							(v211, v212) = (v208, v207);
							break 'b32;
						} else {
							(v211, v212) = (v190, v191);
							break 'b32;
						}
					}
					v213 = bic_r(v192, v211);
					v214 = any(&v213);
					if v214 {
						v216 = ceq_r(v52, splat(3u32 as u32));
						v219 = orr_r(v216, ceq_r(v52, splat(4u32 as u32)));
						v220 = and_r(v213, v219);
						v221 = bsl_r(v220, splat(1u32 as u32), v212);
						v222 = orr_r(v211, v220);
						v223 = bic_r(v213, v222);
						v224 = any(&v223);
						if v224 {
							v227 = i992ac1d2530a5285(cx, fp.wrapping_add(39936), v223[0], v223[1], a0[0], a0[1], a0[2], a0[3], a1, a2[0], a2[1], a2[2], a2[3], a3, a4, a5, a6, a7, a8[0], a8[1], a9[0], a9[1], a10, 0u64, 0u32);
							v228 = bsl_r(v223, v227, v221);
							v94 = v228;
							break 'b11;
						} else {
							v94 = v221;
							break 'b11;
						}
					} else {
						v94 = v212;
						break 'b11;
					}
				} else {
					v94 = v191;
					break 'b11;
				}
			} else {
				v94 = v108;
				break 'b11;
			}
		} else {
			v94 = v64;
			break 'b11;
		}
	}
	return v94;
}

/// `k0_shape`, called.
pub(super) unsafe extern "C" fn i32f18bf30fdaed74(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v44: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v151: R<4>;
	let mut v371: u64;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v201: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v267: R<2>;
	let mut v315: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v317: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v332: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v263: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v265: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v353: R<2>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v36 = lda_u32(add64(a0, splat64(284u64 as u64)), v3);
	(v38, v39, v40, v41) = (v3, v36, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = add64(a0, splat64(272u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(280u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 2]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
						v81 = lda_u32(add64(a0, splat64(288u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v86);
							v110 = i4713ef05509a924c(cx, fp.wrapping_add(4096), v86[0], v86[1], a0[0], a0[1], a0[2], a0[3], v109[0], v109[1]);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i6e8f1f5389b6ed8e(cx, fp.wrapping_add(5120), v113[0], v113[1], a0[0], a0[1], a0[2], a0[3], v109[0], v109[1]);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						(v38, v39, v40, v41) = (v119, v72, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v133 = i80266c01fed2ca84(cx, fp.wrapping_add(4096), v47[0], v47[1], a0[0], a0[1], a0[2], a0[3], v44[0], v44[1], 26u32);
				v134 = bsl_r(v47, v133, splat(4294967295u32 as u32));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v139 = ceq_r(v137, splat(4294967295u32 as u32));
			v140 = and_r(v3, v139);
			v141 = any(&v140);
			if v141 {
				sta_u32(a3, v140, a2);
				(v146, v147) = (v140, 14u32);
				break 'b19;
			} else {
				(v146, v147) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v148 = bic_r(v3, v146);
			v149 = any(&v148);
			if v149 {
				v151 = fla((fp as u64).wrapping_add(1536), 4);
				v371 = (fp as u64).wrapping_add(1536);
				v152 = i3d771aaa65735c18(cx, fp.wrapping_add(4096), v148[0], v148[1], a0[0], a0[1], a0[2], a0[3], v137[0], v137[1], v371, a3[0], a3[1], a3[2], a3[3]);
				v154 = cne_r(v152, splat(4294967295u32 as u32));
				v155 = and_r(v148, v154);
				v156 = bsl_r(v155, v152, splat(v147 as u32));
				v157 = orr_r(v146, v155);
				v158 = bic_r(v148, v157);
				v159 = any(&v158);
				if v159 {
					v164 = add64(a0, splat64(8u64 as u64));
					v165 = lda_u64(v164, v158);
					v166 = add64(a0, splat64(40u64 as u64));
					v167 = lda_u64(v164, v158);
					v168 = i63d3066ababa10ee(cx, fp.wrapping_add(5120), v158[0], v158[1], v165[0], v165[1], v165[2], v165[3], v166[0], v166[1], v166[2], v166[3], v167[0], v167[1], v167[2], v167[3], a2[0], a2[1]);
					(v171, v172, v173, v174, v175, v176, v177) = (v158, v168, v157, v156, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v178 = any(&v171);
							if v178 {
								v189 = cne_r(v172, splat(4294967295u32 as u32));
								v190 = and_r(v171, v189);
								v191 = any(&v190);
								if v191 {
									'b35: {
										v194 = i282ceef37d438baa(cx, fp.wrapping_add(4096), v190[0], v190[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
										v195 = ceq_r(v194, R([vdupq_n_u32(0); 2]));
										v196 = v195;
										v197 = bic_r(v190, v196);
										v198 = any(&v197);
										if v198 {
											v201 = i6e8f1f5389b6ed8e(cx, fp.wrapping_add(5120), v197[0], v197[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
											v206 = bsl_r(v197, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v201, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(12u32 as u32)), v195);
											v209 = v206;
											break 'b35;
										} else {
											v209 = v195;
											break 'b35;
										}
									}
									'b43: {
										v210 = v209;
										v211 = and_r(v190, v210);
										v212 = bic_r(v190, v211);
										v213 = bic_r(v212, v173);
										v214 = any(&v213);
										if v214 {
											'b46: {
												v216 = i6e8f1f5389b6ed8e(cx, fp.wrapping_add(5120), v213[0], v213[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
												v219 = cne_r(and_r(v216, splat(65535u32 as u32)), splat(41u32 as u32));
												v220 = and_r(v213, v219);
												v221 = any(&v220);
												if v221 {
													sta_u32(a3, v220, a2);
													v233 = bsl_r(v220, splat(15u32 as u32), v174);
													v234 = orr_r(v173, v220);
													(v237, v238) = (v234, v233);
													break 'b46;
												} else {
													(v237, v238) = (v173, v174);
													break 'b46;
												}
											}
											v239 = bic_r(v213, v211);
											v240 = bic_r(v239, v237);
											v241 = any(&v240);
											if v241 {
												'b59: {
													v244 = ceq_r(v175, splat(0u32 as u32));
													v245 = and_r(v240, v244);
													v246 = any(&v245);
													if v246 {
														v249 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(4096), v245[0], v245[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
														v250 = bsl_w(v245, v249, v176);
														v253 = v250;
														break 'b59;
													} else {
														v253 = v176;
														break 'b59;
													}
												}
												'b65: {
													v255 = ceq_r(v175, splat(1u32 as u32));
													v256 = and_r(v240, v255);
													v257 = any(&v256);
													if v257 {
														v259 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(4096), v256[0], v256[1], a0[0], a0[1], a0[2], a0[3], v172[0], v172[1]);
														v260 = bsl_w(v256, v259, v177);
														v263 = v260;
														break 'b65;
													} else {
														v263 = v177;
														break 'b65;
													}
												}
												v265 = bsl_r(v240, add_r(v175, splat(1u32 as u32)), v175);
												(v224, v225, v226, v227, v228) = (v237, v238, v265, v253, v263);
												break 'b43;
											} else {
												(v224, v225, v226, v227, v228) = (v237, v238, v175, v176, v177);
												break 'b43;
											}
										} else {
											(v224, v225, v226, v227, v228) = (v173, v174, v175, v176, v177);
											break 'b43;
										}
									}
									v229 = bic_r(v190, v224);
									v230 = any(&v229);
									if v230 {
										v267 = id51de71e2d537073(cx, fp.wrapping_add(4096), v229[0], v229[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v172[0], v172[1]);
										(v171, v172, v173, v174, v175, v176, v177) = (v229, v267, v224, v225, v226, v227, v228);
										continue 'l25;
									} else {
										(v180, v181, v182, v183, v184) = (v224, v228, v226, v225, v227);
										break 'b30;
									}
								} else {
									(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
									break 'b30;
								}
							} else {
								(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
								break 'b30;
							}
						}
						v185 = bic_r(v158, v180);
						v186 = any(&v185);
						if v186 {
							'b40: {
								v270 = add64(a0, splat64(232u64 as u64));
								v271 = lda_u64(v270, v185);
								v272 = eq64(v181, v271);
								v273 = v272;
								v274 = and_r(v185, v273);
								v275 = lda_u64(v270, v274);
								v277 = and_r(v272, ne64(v275, splat64((0i64 as i64) as u64)));
								v279 = and_r(v277, ceq_r(v182, splat(3u32 as u32)));
								v280 = add64(a0, splat64(240u64 as u64));
								v281 = lda_u64(v280, v185);
								v282 = eq64(v181, v281);
								v283 = v282;
								v284 = and_r(v185, v283);
								v285 = lda_u64(v280, v284);
								v287 = and_r(v282, ne64(v285, splat64((0i64 as i64) as u64)));
								v288 = clt_r(v182, splat(3u32 as u32));
								v292 = orr_r(v288, ceq_r(orr_r(v279, v287), R([vdupq_n_u32(0); 2])));
								v293 = and_r(v185, v292);
								v294 = any(&v293);
								if v294 {
									sta_u32(a3, v293, a2);
									v298 = bsl_r(v293, splat(15u32 as u32), v183);
									v299 = orr_r(v180, v293);
									(v302, v303) = (v299, v298);
									break 'b40;
								} else {
									(v302, v303) = (v180, v183);
									break 'b40;
								}
							}
							v304 = bic_r(v185, v302);
							v305 = any(&v304);
							if v305 {
								v307 = lda_u64(v164, v304);
								v308 = lda_u64(v164, v304);
								v309 = i63d3066ababa10ee(cx, fp.wrapping_add(5120), v304[0], v304[1], v307[0], v307[1], v307[2], v307[3], v166[0], v166[1], v166[2], v166[3], v308[0], v308[1], v308[2], v308[3], a2[0], a2[1]);
								(v312, v313, v314) = (v304, v309, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v315 = any(&v312);
										if v315 {
											v320 = cne_r(v313, splat(4294967295u32 as u32));
											v321 = and_r(v312, v320);
											v322 = any(&v321);
											if v322 {
												'b64: {
													v325 = i282ceef37d438baa(cx, fp.wrapping_add(4096), v321[0], v321[1], a0[0], a0[1], a0[2], a0[3], v313[0], v313[1]);
													v326 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
													v327 = v326;
													v328 = bic_r(v321, v327);
													v329 = any(&v328);
													if v329 {
														v332 = i6e8f1f5389b6ed8e(cx, fp.wrapping_add(5120), v328[0], v328[1], a0[0], a0[1], a0[2], a0[3], v313[0], v313[1]);
														v337 = bsl_r(v328, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v332, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(12u32 as u32)), v326);
														v340 = v337;
														break 'b64;
													} else {
														v340 = v326;
														break 'b64;
													}
												}
												'b70: {
													v341 = v340;
													v342 = and_r(v321, v341);
													v343 = bic_r(v321, v342);
													v344 = bic_r(v343, v302);
													v345 = any(&v344);
													if v345 {
														'b71: {
															v348 = cge_r(v314, splat(2u32 as u32));
															v349 = and_r(v344, v348);
															v350 = any(&v349);
															if v350 {
																v358 = lda_u64(add64(a0, splat64(176u64 as u64)), v349);
																v359 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v360 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(4096), v349[0], v349[1], a0[0], a0[1], a0[2], a0[3], v313[0], v313[1]);
																{ let c0: R<4> = cat_w(a2, R([vdupq_n_u32(0); 2])); i1db6571f4fddd4ae(cx, fp.wrapping_add(4096), v349[0], v349[1], a1[0], a1[1], a1[2], a1[3], 8u32, v358[0], v358[1], v358[2], v358[3], v359[0], v359[1], v359[2], v359[3], v184[0], v184[1], v184[2], v184[3], v181[0], v181[1], v181[2], v181[3], v360[0], v360[1], v360[2], v360[3], c0[0], c0[1], c0[2], c0[3]) };
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v366 = bsl_r(v344, add_r(v314, splat(1u32 as u32)), v314);
														v353 = v366;
														break 'b70;
													} else {
														v353 = v314;
														break 'b70;
													}
												}
												v354 = bic_r(v321, v302);
												v355 = any(&v354);
												if v355 {
													v368 = id51de71e2d537073(cx, fp.wrapping_add(4096), v354[0], v354[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v313[0], v313[1]);
													(v312, v313, v314) = (v354, v368, v353);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v317 = bsl_r(v304, splat(4294967295u32 as u32), v303);
									v162 = v317;
									break 'b24;
								}
							} else {
								v162 = v303;
								break 'b24;
							}
						} else {
							v162 = v183;
							break 'b24;
						}
					}
				} else {
					v162 = v156;
					break 'b24;
				}
			} else {
				v162 = splat(v147 as u32);
				break 'b24;
			}
		}
		return v162;
	}
}

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i3342f26e96069ab5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v341: R<4>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v370: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v384: bool;
	let mut v443: R<4>;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<4>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v173: u64;
	let mut v174: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v399: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v484: R<4>;
	let mut v485: u64;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: bool;
	let mut v492: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v407: R<2>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v518: u64;
	let mut v519: u64;
	let mut v493: R<4>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v212: u64;
	let mut v213: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v419: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v543: R<4>;
	let mut v544: R<4>;
	let mut v545: u64;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v231: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v552: u64;
	let mut v553: u64;
	let mut v557: u64;
	let mut v558: u64;
	let mut v621: R<4>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v440: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v628: R<2>;
	let mut v629: bool;
	let mut v632: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v570: bool;
	let mut v635: R<4>;
	let mut v636: u64;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v633: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v255: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v643: u64;
	let mut v644: u64;
	let mut v648: u64;
	let mut v649: u64;
	let mut v662: bool;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: bool;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v683: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: bool;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v314: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v692: R<2>;
	let mut v694: R<2>;
	let mut v697: R<2>;
	let mut v745: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v618: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v752: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v702: R<2>;
	let mut v704: R<2>;
	let mut v707: R<2>;
	let mut v760: R<4>;
	let mut v761: u64;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v768: u64;
	let mut v769: u64;
	let mut v773: u64;
	let mut v774: u64;
	let mut v783: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v798: bool;
	let mut v789: R<2>;
	let mut v790: bool;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v721: R<2>;
	let mut v722: bool;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: bool;
	let mut v923: R<2>;
	let mut v924: u32;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v728: R<2>;
	let mut v810: R<4>;
	let mut v811: R<4>;
	let mut v812: u64;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: bool;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v928: bool;
	let mut v819: u64;
	let mut v820: u64;
	let mut v824: u64;
	let mut v825: u64;
	let mut v937: R<2>;
	let mut v938: R<2>;
	let mut v939: bool;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v835: R<2>;
	let mut v836: u32;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: bool;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v840: bool;
	let mut v949: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: R<2>;
	let mut v956: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v861: R<2>;
	let mut v963: R<2>;
	let mut v964: R<2>;
	let mut v965: bool;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v967: R<2>;
	let mut v969: R<2>;
	let mut v972: R<2>;
	let mut v872: R<2>;
	let mut v874: R<2>;
	let mut v877: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: bool;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: bool;
	let mut v977: R<2>;
	let mut v979: R<2>;
	let mut v982: R<2>;
	let mut v882: R<2>;
	let mut v884: R<2>;
	let mut v887: R<2>;
	let mut v983: R<2>;
	let mut v984: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v987: bool;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: bool;
	let mut v989: R<2>;
	let mut v990: R<2>;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: R<2>;
	let mut v892: R<2>;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v999: R<2>;
	let mut v1000: R<2>;
	let mut v996: R<2>;
	let mut v997: bool;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v902: bool;
	let mut v1003: u32;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v911: R<2>;
	let mut v912: bool;
	let mut v918: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v32 = add64(a0, splat64(184u64 as u64));
		v33 = lda_u64(v32, v3);
		v34 = add64(a0, splat64(176u64 as u64));
		v35 = lda_u64(v34, v3);
		v39 = lda_u32_o(add64(v35, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v40 = id283bf94ed8b0df3(cx, fp.wrapping_add(37376), v3[0], v3[1], v33[0], v33[1], v33[2], v33[3], v39[0], v39[1]);
		v42 = ceq_r(v40, splat(4294967295u32 as u32));
		v43 = and_r(v3, v42);
		v44 = bic_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v47 = lda_u64(v34, v44);
				v49 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v51 = lda_u32_o(add64(v47, v49), v44);
				v55 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v51.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v56 = and_r(v44, v55);
				v57 = any(&v56);
				if v57 {
					'b11: {
						v62 = lda_u64(v34, v56);
						v64 = lda_u32_o(add64(v62, v49), v56);
						v66 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v67 = add64(a0, splat64(192u64 as u64));
						v68 = lda_u64(v67, v56);
						v69 = lda_u64(v67, v56);
						v71 = lda_u32_o(add64(v69, splat64(324u64 as u64)), v56);
						v78 = lda_u32_o(add64(v68, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v71, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
						v80 = i135cd9dedcf65d97(cx, fp.wrapping_add(37376), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v40[0], v40[1], v66[0], v66[1], v78[0], v78[1]);
						v81 = lda_u64(v32, v56);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = i1676ee59f066ab98(cx, fp.wrapping_add(37376), v56[0], v56[1], v81[0], v81[1], v81[2], v81[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1]);
						v85 = ceq_r(v80, splat(4294967295u32 as u32));
						v86 = and_r(v56, v85);
						v87 = any(&v86);
						if v87 {
							'b14: {
								v97 = cne_r(v83, splat(4294967295u32 as u32));
								v98 = and_r(v86, v97);
								v99 = bic_r(v86, v97);
								v100 = any(&v98);
								if v100 {
									v108 = { let c0: R<2> = splat(0u32 as u32); i055199a235c73d39(cx, fp.wrapping_add(37376), v98[0], v98[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v83[0], v83[1], a3, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], c0[0], c0[1]) };
									v111 = v108;
									break 'b14;
								} else {
									v111 = splat(v15 as u32);
									break 'b14;
								}
							}
							v113 = bsl_r(v86, bsl_r(v99, splat(0u32 as u32), v111), splat(0u32 as u32));
							v114 = orr_r(v43, v86);
							(v103, v104) = (v114, v113);
							break 'b11;
						} else {
							(v103, v104) = (v43, splat(0u32 as u32));
							break 'b11;
						}
					}
					v105 = bic_r(v56, v103);
					v106 = any(&v105);
					if v106 {
						v116 = lda_u64(v34, v105);
						v118 = lda_u32_o(add64(v116, v49), v105);
						v121 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v118.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v122 = lda_u64(v32, v105);
						v129 = lda_u32_o(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v105);
						v130 = ceq_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v121, v130);
						v133 = and_r(v105, v132);
						v134 = bsl_r(v133, splat(0u32 as u32), v104);
						v135 = orr_r(v103, v133);
						v136 = bic_r(v105, v135);
						v137 = any(&v136);
						if v137 {
							'b31: {
								v140 = v121;
								v141 = and_r(v136, v140);
								v142 = bic_r(v136, v140);
								v143 = any(&v141);
								if v143 {
									v146 = v130;
									v147 = bic_r(v141, v146);
									v148 = any(&v147);
									if v148 {
										'b45: {
											v165 = fla((fp as u64).wrapping_add(43264), 80);
											v166 = (l64(a0)[first(&v147) & 7] as u64);
											v168 = eq64(a0, splat64(v166 as u64));
											v169 = bic_r(v147, v168);
											v170 = any(&v169);
											if v170 {
												v173 = (fp as u64).wrapping_add(43264);
												v174 = (fp as u64).wrapping_add(55296);
												i6098d306b71ec322(cx, fp.wrapping_add(46592), v147[0], v147[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v173.wrapping_sub(v174));
												break 'b45;
											} else {
												v178 = (fp as u64).wrapping_add(43264);
												v179 = (fp as u64).wrapping_add(55296);
												i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v147[0], v147[1], v166, v129[0], v129[1], v178.wrapping_sub(v179));
												break 'b45;
											}
										}
										v184 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v185 = bsl_r(v147, v184, splat(0u32 as u32));
										v151 = v185;
										break 'b31;
									} else {
										v151 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v151 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b46: {
								v152 = bsl_r(v142, splat(0u32 as u32), v151);
								v153 = lda_u64(v32, v136);
								v154 = i1676ee59f066ab98(cx, fp.wrapping_add(37376), v136[0], v136[1], v153[0], v153[1], v153[2], v153[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1]);
								v155 = lda_u64(v34, v136);
								v157 = lda_u32_o(add64(v155, v49), v136);
								v160 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v157.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v161 = v160;
								v162 = and_r(v136, v161);
								v163 = any(&v162);
								if v163 {
									v187 = lda_u64(v67, v162);
									v188 = lda_u64(v67, v162);
									v190 = lda_u32_o(add64(v188, splat64(324u64 as u64)), v162);
									v197 = lda_u32_o(add64(v187, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v190, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v162);
									v200 = bsl_r(v162, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v197.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v160);
									v203 = v200;
									break 'b46;
								} else {
									v203 = v160;
									break 'b46;
								}
							}
							'b58: {
								v204 = fla((fp as u64).wrapping_add(12544), 368);
								v205 = fla((fp as u64).wrapping_add(24320), 368);
								v206 = (l64(a0)[first(&v136) & 7] as u64);
								v208 = eq64(a0, splat64(v206 as u64));
								v209 = bic_r(v136, v208);
								v210 = any(&v209);
								if v210 {
									v212 = (fp as u64).wrapping_add(24320);
									v213 = (fp as u64).wrapping_add(72192);
									i9f6eba39ae8f3926(cx, fp.wrapping_add(37376), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v212.wrapping_sub(v213));
									break 'b58;
								} else {
									v217 = (fp as u64).wrapping_add(24320);
									v218 = (fp as u64).wrapping_add(72192);
									i2d7b96281fc4648d(cx, fp.wrapping_add(37376), v136[0], v136[1], v206, a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v217.wrapping_sub(v218));
									break 'b58;
								}
							}
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v136, 368);
							i5869af68183b4f48(cx, fp.wrapping_add(37376), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v204[0], v204[1], v204[2], v204[3], v40[0], v40[1], v154[0], v154[1]);
							v224 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(37376), v136[0], v136[1], v204[0], v204[1], v204[2], v204[3]);
							(v226, v227, v228, v229, v230) = (v136, v224, v135, splat(0u32 as u32), v134);
							'l64: loop {
								'b81: {
									v231 = any(&v226);
									if v231 {
										v240 = cne_r(v227, splat(4294967295u32 as u32));
										v241 = and_r(v226, v240);
										v242 = any(&v241);
										if v242 {
											'b97: {
												v245 = and_r(v241, v140);
												v246 = any(&v245);
												if v246 {
													'b106: {
														v249 = cge_r(v227, v152);
														v250 = v249;
														v251 = bic_r(v245, v250);
														v252 = any(&v251);
														if v252 {
															v262 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v251[0], v251[1], a0[0], a0[1], a0[2], a0[3], v129[0], v129[1], v227[0], v227[1]);
															v264 = bsl_r(v251, ceq_r(v262, R([vdupq_n_u32(0); 2])), v249);
															v267 = v264;
															break 'b106;
														} else {
															v267 = v249;
															break 'b106;
														}
													}
													v268 = bsl_r(v245, v267, v121);
													v255 = v268;
													break 'b97;
												} else {
													v255 = v121;
													break 'b97;
												}
											}
											'b117: {
												v256 = v255;
												v257 = and_r(v241, v256);
												v258 = bic_r(v241, v257);
												v259 = bic_r(v258, v228);
												v260 = any(&v259);
												if v260 {
													v270 = i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v259[0], v259[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v80[0], v80[1], v227[0], v227[1]);
													v272 = ceq_r(v270, R([vdupq_n_u32(0); 2]));
													v273 = and_r(v259, v272);
													v274 = orr_r(v257, v273);
													v275 = bic_r(v259, v274);
													v276 = bic_r(v275, v228);
													v277 = any(&v276);
													if v277 {
														'b132: {
															v286 = cne_r(v154, splat(4294967295u32 as u32));
															v287 = v286;
															v288 = and_r(v276, v287);
															v289 = any(&v288);
															if v289 {
																v292 = lda_u64(v32, v288);
																v293 = i7fdbc4dedd17fd4f(cx, fp.wrapping_add(37376), v288[0], v288[1], a0[0], a0[1], a0[2], a0[3], v292[0], v292[1], v292[2], v292[3], v82[0], v82[1], v82[2], v82[3], v40[0], v40[1], v154[0], v154[1], v80[0], v80[1], v227[0], v227[1], v203[0], v203[1]);
																v295 = bsl_r(v288, ceq_r(v293, R([vdupq_n_u32(0); 2])), v286);
																v298 = v295;
																break 'b132;
															} else {
																v298 = v286;
																break 'b132;
															}
														}
														v299 = v298;
														v300 = and_r(v276, v299);
														v301 = orr_r(v274, v300);
														v302 = bic_r(v276, v301);
														v303 = bic_r(v302, v228);
														v304 = any(&v303);
														if v304 {
															v306 = { let c0: R<2> = splat((1i64 as i32) as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v303[0], v303[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v227[0], v227[1], c0[0], c0[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v229[0], v229[1]) };
															v307 = bsl_r(v303, v306, v229);
															if a3 {
																v310 = bsl_r(v303, v306, v230);
																v311 = orr_r(v228, v303);
																(v280, v281, v282) = (v311, v307, v310);
																break 'b117;
															} else {
																(v280, v281, v282) = (v228, v307, v230);
																break 'b117;
															}
														} else {
															(v280, v281, v282) = (v228, v229, v230);
															break 'b117;
														}
													} else {
														(v280, v281, v282) = (v228, v229, v230);
														break 'b117;
													}
												} else {
													(v280, v281, v282) = (v228, v229, v230);
													break 'b117;
												}
											}
											v283 = bic_r(v241, v280);
											v284 = any(&v283);
											if v284 {
												v314 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(37376), v283[0], v283[1], v204[0], v204[1], v204[2], v204[3]);
												(v226, v227, v228, v229, v230) = (v283, v314, v280, v281, v282);
												continue 'l64;
											} else {
												(v233, v234, v235) = (v280, v281, v282);
												break 'b81;
											}
										} else {
											(v233, v234, v235) = (v228, v229, v230);
											break 'b81;
										}
									} else {
										(v233, v234, v235) = (v228, v229, v230);
										break 'b81;
									}
								}
								v236 = bic_r(v136, v233);
								v237 = any(&v236);
								if v237 {
									'b109: {
										v318 = cne_r(v154, splat(4294967295u32 as u32));
										v319 = and_r(v236, v318);
										v320 = bic_r(v236, v318);
										v321 = any(&v319);
										if v321 {
											v324 = i055199a235c73d39(cx, fp.wrapping_add(37376), v319[0], v319[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v154[0], v154[1], a3, a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v234[0], v234[1]);
											v327 = v324;
											break 'b109;
										} else {
											v327 = splat(v15 as u32);
											break 'b109;
										}
									}
									v329 = bsl_r(v236, bsl_r(v320, v234, v327), v235);
									v330 = orr_r(v233, v236);
									(v90, v91, v92) = (v330, v329, v234);
									break 'b8;
								} else {
									(v90, v91, v92) = (v233, v235, v234);
									break 'b8;
								}
							}
						} else {
							(v90, v91, v92) = (v135, v134, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v90, v91, v92) = (v103, v104, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v90, v91, v92) = (v43, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v93 = bic_r(v44, v90);
			v94 = any(&v93);
			if v94 {
				'b23: {
					v332 = lda_u64(v32, v93);
					v333 = add64(a0, splat64(200u64 as u64));
					v334 = iffb9066a4485eb9e(cx, fp.wrapping_add(37376), v93[0], v93[1], v332[0], v332[1], v332[2], v332[3], v333[0], v333[1], v333[2], v333[3], v40[0], v40[1]);
					v336 = cne_r(v334, splat(4294967295u32 as u32));
					v337 = and_r(v93, v336);
					v338 = any(&v337);
					if v338 {
						v341 = fla((fp as u64).wrapping_add(37376), 56);
						cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v337, 56);
						v343 = fla((fp as u64).wrapping_add(37384), 56);
						v344 = ld_u64(((fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v349 = lda_u32_o(add64(v344, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v334)), R([vdupq_n_u32(0); 2]))), v337);
						v350 = id2ebeb2a956237c6(cx, fp.wrapping_add(37376), v337[0], v337[1], v333[0], v333[1], v333[2], v333[3], v334[0], v334[1]);
						v352 = cge_r(v349, v350);
						v353 = and_r(v337, v352);
						v354 = bsl_r(v353, splat(0u32 as u32), v91);
						v355 = orr_r(v90, v353);
						v356 = bic_r(v337, v355);
						v357 = any(&v356);
						if v357 {
							v366 = fla((fp as u64).wrapping_add(43008), 56);
							cpy(at((fp as u64).wrapping_add(43008), iota(0), 56), l64(v333), &v356, 56);
							v368 = ld_u64(((fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v369 = fla((fp as u64).wrapping_add(43040), 56);
							v370 = ld_u32(((fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v375 = lda_u32_o(add64(v368, mul64(cat_w(add_r(v370, v334), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v356);
							v376 = iac68457e1027d9d1(cx, fp.wrapping_add(45568), v356[0], v356[1], a0[0], a0[1], a0[2], a0[3], v375[0], v375[1]);
							(v379, v380, v381, v382, v383) = (v356, v349, v355, v92, v354);
							'l26: loop {
								'b42: {
									v384 = any(&v379);
									if v384 {
										v394 = clt_r(v380, v350);
										v395 = and_r(v379, v394);
										v396 = any(&v395);
										if v396 {
											'b54: {
												v399 = i0946998f55ddd083(cx, fp.wrapping_add(37376), v395[0], v395[1], a0[0], a0[1], a0[2], a0[3]);
												v401 = ne64(v399, splat64(0u64 as u64));
												v402 = and_r(v395, v401);
												v403 = any(&v402);
												if v403 {
													{ let mut b = bits(&v402); if b != 0 { let a = l64(add64(v399, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b54;
												} else {
													break 'b54;
												}
											}
											'b67: {
												v410 = if3f05f9f7d99b579(cx, fp.wrapping_add(37376), v395[0], v395[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v376[0], v376[1], v376[2], v376[3], v380[0], v380[1]);
												v412 = ceq_r(v410, R([vdupq_n_u32(0); 2]));
												v413 = and_r(v395, v412);
												v414 = bic_r(v395, v413);
												v415 = bic_r(v414, v381);
												v416 = any(&v415);
												if v416 {
													v419 = lda_u64(add64(v376, splat64(600u64 as u64)), v415);
													v425 = lda_u32(add64(v376, add64(v419, cat_w(mul_r(splat(4u32 as u32), v380), R([vdupq_n_u32(0); 2])))), v415);
													v426 = i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v415[0], v415[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v380[0], v380[1], v425[0], v425[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v382[0], v382[1]);
													v427 = bsl_r(v415, v426, v382);
													if a3 {
														v436 = bsl_r(v415, v426, v383);
														v437 = orr_r(v381, v415);
														(v430, v431, v432) = (v437, v427, v436);
														break 'b67;
													} else {
														(v430, v431, v432) = (v381, v427, v383);
														break 'b67;
													}
												} else {
													(v430, v431, v432) = (v381, v382, v383);
													break 'b67;
												}
											}
											v433 = bic_r(v395, v430);
											v434 = any(&v433);
											if v434 {
												v440 = add_r(v380, splat(1u32 as u32));
												(v379, v380, v381, v382, v383) = (v433, v440, v430, v431, v432);
												continue 'l26;
											} else {
												(v386, v387, v388) = (v430, v431, v432);
												break 'b42;
											}
										} else {
											(v386, v387, v388) = (v381, v382, v383);
											break 'b42;
										}
									} else {
										(v386, v387, v388) = (v381, v382, v383);
										break 'b42;
									}
								}
								v389 = bic_r(v356, v386);
								v390 = bsl_r(v389, v387, v388);
								v391 = orr_r(v386, v389);
								(v360, v361, v362) = (v391, v390, v387);
								break 'b23;
							}
						} else {
							(v360, v361, v362) = (v355, v354, v92);
							break 'b23;
						}
					} else {
						(v360, v361, v362) = (v90, v91, v92);
						break 'b23;
					}
				}
				v363 = bic_r(v93, v360);
				v364 = any(&v363);
				if v364 {
					v443 = fla((fp as u64).wrapping_add(37376), 56);
					cpy(at((fp as u64).wrapping_add(37376), iota(0), 56), l64(v333), &v363, 56);
					v445 = fla((fp as u64).wrapping_add(37416), 56);
					v446 = ld_u32(((fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v447 = cle_r(v446, splat(1u32 as u32));
					v448 = v447;
					v449 = bic_r(v363, v448);
					v450 = fla((fp as u64).wrapping_add(37420), 56);
					v451 = ld_u32(((fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v455 = ceq_r(orr_r(v447, ceq_r(v451, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v456 = and_r(v363, v455);
					v457 = bsl_r(v456, splat(0u32 as u32), v361);
					v458 = orr_r(v360, v456);
					v459 = bic_r(v363, v458);
					v460 = any(&v459);
					if v460 {
						'b51: {
							v463 = lda_u64(v32, v459);
							v464 = mul_r(splat(8u32 as u32), v40);
							v470 = lda_u32_o(add64(v463, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v459);
							v471 = lda_u64(v32, v459);
							v477 = lda_u32_o(add64(v471, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v464, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v459);
							v478 = ceq_r(v470, splat(4294967295u32 as u32));
							v479 = v478;
							v480 = bic_r(v459, v479);
							v481 = any(&v480);
							if v481 {
								'b55: {
									v484 = fla((fp as u64).wrapping_add(43264), 80);
									v485 = (l64(a0)[first(&v480) & 7] as u64);
									v487 = eq64(a0, splat64(v485 as u64));
									v488 = bic_r(v480, v487);
									v489 = any(&v488);
									if v489 {
										v513 = (fp as u64).wrapping_add(43264);
										v514 = (fp as u64).wrapping_add(55296);
										i6098d306b71ec322(cx, fp.wrapping_add(46592), v480[0], v480[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], v513.wrapping_sub(v514));
										break 'b55;
									} else {
										v518 = (fp as u64).wrapping_add(43264);
										v519 = (fp as u64).wrapping_add(55296);
										i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v480[0], v480[1], v485, v470[0], v470[1], v518.wrapping_sub(v519));
										break 'b55;
									}
								}
								v524 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v525 = bsl_r(v480, v524, splat(0u32 as u32));
								v492 = v525;
								break 'b51;
							} else {
								v492 = splat(0u32 as u32);
								break 'b51;
							}
						}
						'b63: {
							v493 = lda_u64(v34, v459);
							v495 = lda_u32_o(add64(v493, v49), v459);
							v499 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v495.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v500 = bic_r(v459, v499);
							v502 = bsl_r(v500, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v503 = i1b73302785496f87(cx, fp.wrapping_add(37376), v459[0], v459[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
							v504 = v502;
							v505 = i3624dab4ea02ca78(cx, fp.wrapping_add(37376), v459[0], v459[1], v333[0], v333[1], v333[2], v333[3], v504[0], v504[1], v503[0], v503[1]);
							v506 = sub_r(R([vdupq_n_u32(0); 2]), v504);
							v507 = i3624dab4ea02ca78(cx, fp.wrapping_add(37376), v459[0], v459[1], v333[0], v333[1], v333[2], v333[3], v506[0], v506[1], v503[0], v503[1]);
							v509 = ceq_r(v477, splat(4294967295u32 as u32));
							v510 = and_r(v459, v509);
							v511 = any(&v510);
							if v511 {
								v529 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 2])));
								v530 = and_r(v510, v529);
								v531 = bsl_r(v530, splat(0u32 as u32), v457);
								v532 = orr_r(v458, v530);
								v533 = bic_r(v510, v532);
								v534 = any(&v533);
								if v534 {
									'b76: {
										v543 = fla((fp as u64).wrapping_add(12800), 368);
										v544 = fla((fp as u64).wrapping_add(24576), 368);
										v545 = (l64(a0)[first(&v533) & 7] as u64);
										v547 = eq64(a0, splat64(v545 as u64));
										v548 = bic_r(v533, v547);
										v549 = any(&v548);
										if v549 {
											v552 = (fp as u64).wrapping_add(24576);
											v553 = (fp as u64).wrapping_add(55296);
											i5530031b11d6037d(cx, fp.wrapping_add(37376), v533[0], v533[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], v552.wrapping_sub(v553));
											break 'b76;
										} else {
											v557 = (fp as u64).wrapping_add(24576);
											v558 = (fp as u64).wrapping_add(55296);
											i36ab32d4124624fa(cx, fp.wrapping_add(37376), v533[0], v533[1], v545, v470[0], v470[1], v557.wrapping_sub(v558));
											break 'b76;
										}
									}
									cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v533, 368);
									v563 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(37376), v533[0], v533[1], v543[0], v543[1], v543[2], v543[3]);
									(v565, v566, v567, v568, v569) = (v533, v563, v532, v362, v531);
									'l82: loop {
										'b102: {
											v570 = any(&v565);
											if v570 {
												v580 = cne_r(v566, splat(4294967295u32 as u32));
												v581 = and_r(v565, v580);
												v582 = any(&v581);
												if v582 {
													'b118: {
														v585 = i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v581[0], v581[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], v566[0], v566[1]);
														v586 = ceq_r(v585, R([vdupq_n_u32(0); 2]));
														v587 = v586;
														v588 = bic_r(v581, v587);
														v589 = any(&v588);
														if v589 {
															v592 = i3663aba74405b7ba(cx, fp.wrapping_add(37376), v588[0], v588[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v566[0], v566[1], (-1i64 as i32));
															v594 = bsl_r(v588, ceq_r(v592, R([vdupq_n_u32(0); 2])), v586);
															v597 = v594;
															break 'b118;
														} else {
															v597 = v586;
															break 'b118;
														}
													}
													'b135: {
														v598 = v597;
														v599 = and_r(v581, v598);
														v600 = bic_r(v581, v599);
														v601 = bic_r(v600, v567);
														v602 = any(&v601);
														if v602 {
															v604 = i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v601[0], v601[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v566[0], v566[1], v506[0], v506[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v568[0], v568[1]);
															v605 = bsl_r(v601, v604, v568);
															if a3 {
																v614 = bsl_r(v601, v604, v569);
																v615 = orr_r(v567, v601);
																(v608, v609, v610) = (v615, v605, v614);
																break 'b135;
															} else {
																(v608, v609, v610) = (v567, v605, v569);
																break 'b135;
															}
														} else {
															(v608, v609, v610) = (v567, v568, v569);
															break 'b135;
														}
													}
													v611 = bic_r(v581, v608);
													v612 = any(&v611);
													if v612 {
														v618 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(37376), v611[0], v611[1], v543[0], v543[1], v543[2], v543[3]);
														(v565, v566, v567, v568, v569) = (v611, v618, v608, v609, v610);
														continue 'l82;
													} else {
														(v572, v573, v574) = (v608, v609, v610);
														break 'b102;
													}
												} else {
													(v572, v573, v574) = (v567, v568, v569);
													break 'b102;
												}
											} else {
												(v572, v573, v574) = (v567, v568, v569);
												break 'b102;
											}
										}
										v575 = bic_r(v533, v572);
										v576 = bsl_r(v575, v573, v574);
										v577 = orr_r(v572, v575);
										(v537, v538, v539) = (v577, v573, v576);
										break 'b63;
									}
								} else {
									(v537, v538, v539) = (v532, v362, v531);
									break 'b63;
								}
							} else {
								(v537, v538, v539) = (v458, v362, v457);
								break 'b63;
							}
						}
						v540 = bic_r(v459, v537);
						v541 = any(&v540);
						if v541 {
							'b85: {
								v621 = i0946998f55ddd083(cx, fp.wrapping_add(37376), v540[0], v540[1], a0[0], a0[1], a0[2], a0[3]);
								v622 = v505;
								v623 = and_r(v540, v622);
								v624 = bic_r(v540, v622);
								v625 = any(&v623);
								if v625 {
									v628 = bic_r(v623, v509);
									v629 = any(&v628);
									if v629 {
										'b103: {
											v635 = fla((fp as u64).wrapping_add(43264), 80);
											v636 = (l64(a0)[first(&v628) & 7] as u64);
											v638 = eq64(a0, splat64(v636 as u64));
											v639 = bic_r(v628, v638);
											v640 = any(&v639);
											if v640 {
												v643 = (fp as u64).wrapping_add(43264);
												v644 = (fp as u64).wrapping_add(55296);
												i6098d306b71ec322(cx, fp.wrapping_add(46592), v628[0], v628[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], v643.wrapping_sub(v644));
												break 'b103;
											} else {
												v648 = (fp as u64).wrapping_add(43264);
												v649 = (fp as u64).wrapping_add(55296);
												i0cbfdec812daf0ed(cx, fp.wrapping_add(46592), v628[0], v628[1], v636, v477[0], v477[1], v648.wrapping_sub(v649));
												break 'b103;
											}
										}
										v654 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v655 = bsl_r(v628, v654, splat(0u32 as u32));
										v632 = v655;
										break 'b85;
									} else {
										v632 = splat(0u32 as u32);
										break 'b85;
									}
								} else {
									v632 = splat(v15 as u32);
									break 'b85;
								}
							}
							v633 = bsl_r(v624, v492, v632);
							(v657, v658, v659, v660, v661) = (v540, v492, v537, v538, v539);
							'l94: loop {
								'b114: {
									v662 = any(&v657);
									if v662 {
										v671 = clt_r(v658, v633);
										v672 = and_r(v657, v671);
										v673 = any(&v672);
										if v673 {
											'b129: {
												v677 = ne64(v621, splat64(0u64 as u64));
												v678 = and_r(v672, v677);
												v679 = any(&v678);
												if v679 {
													{ let mut b = bits(&v678); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b129;
												} else {
													break 'b129;
												}
											}
											'b143: {
												v686 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v672[0], v672[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], v658[0], v658[1]);
												v687 = ceq_r(v686, R([vdupq_n_u32(0); 2]));
												v688 = v687;
												v689 = bic_r(v672, v688);
												v690 = any(&v689);
												if v690 {
													v692 = i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v689[0], v689[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v477[0], v477[1], v658[0], v658[1]);
													v694 = bsl_r(v689, ceq_r(v692, R([vdupq_n_u32(0); 2])), v687);
													v697 = v694;
													break 'b143;
												} else {
													v697 = v687;
													break 'b143;
												}
											}
											'b153: {
												v698 = v697;
												v699 = bic_r(v672, v698);
												v700 = any(&v699);
												if v700 {
													v702 = i3663aba74405b7ba(cx, fp.wrapping_add(37376), v699[0], v699[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v658[0], v658[1], (1i64 as i32));
													v704 = bsl_r(v699, ceq_r(v702, R([vdupq_n_u32(0); 2])), v697);
													v707 = v704;
													break 'b153;
												} else {
													v707 = v697;
													break 'b153;
												}
											}
											'b165: {
												v708 = v707;
												v709 = and_r(v672, v708);
												v710 = bic_r(v672, v709);
												v711 = bic_r(v710, v659);
												v712 = any(&v711);
												if v712 {
													v714 = i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v711[0], v711[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v658[0], v658[1], v504[0], v504[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v660[0], v660[1]);
													v715 = bsl_r(v711, v714, v660);
													if a3 {
														v724 = bsl_r(v711, v714, v661);
														v725 = orr_r(v659, v711);
														(v718, v719, v720) = (v725, v715, v724);
														break 'b165;
													} else {
														(v718, v719, v720) = (v659, v715, v661);
														break 'b165;
													}
												} else {
													(v718, v719, v720) = (v659, v660, v661);
													break 'b165;
												}
											}
											v721 = bic_r(v672, v718);
											v722 = any(&v721);
											if v722 {
												v728 = add_r(v658, splat(1u32 as u32));
												(v657, v658, v659, v660, v661) = (v721, v728, v718, v719, v720);
												continue 'l94;
											} else {
												(v664, v665, v666) = (v718, v719, v720);
												break 'b114;
											}
										} else {
											(v664, v665, v666) = (v659, v660, v661);
											break 'b114;
										}
									} else {
										(v664, v665, v666) = (v659, v660, v661);
										break 'b114;
									}
								}
								v667 = bic_r(v540, v664);
								v668 = any(&v667);
								if v668 {
									v733 = orr_r(v478, ceq_r(v507, R([vdupq_n_u32(0); 2])));
									v734 = and_r(v667, v733);
									v735 = bsl_r(v734, v665, v666);
									v736 = orr_r(v664, v734);
									v737 = bic_r(v667, v736);
									v738 = any(&v737);
									if v738 {
										(v743, v744) = (v737, v477);
										'l138: loop {
											'b152: {
												v745 = any(&v743);
												if v745 {
													v752 = cne_r(v744, splat(4294967295u32 as u32));
													v755 = and_r(v752, cne_r(v744, v470));
													v756 = and_r(v743, v755);
													v757 = any(&v756);
													if v757 {
														'b160: {
															v760 = fla((fp as u64).wrapping_add(13312), 80);
															v761 = (l64(a0)[first(&v756) & 7] as u64);
															v763 = eq64(a0, splat64(v761 as u64));
															v764 = bic_r(v756, v763);
															v765 = any(&v764);
															if v765 {
																v768 = (fp as u64).wrapping_add(13312);
																v769 = (fp as u64).wrapping_add(46080);
																i6098d306b71ec322(cx, fp.wrapping_add(37376), v756[0], v756[1], a0[0], a0[1], a0[2], a0[3], v744[0], v744[1], v768.wrapping_sub(v769));
																break 'b160;
															} else {
																v773 = (fp as u64).wrapping_add(13312);
																v774 = (fp as u64).wrapping_add(46080);
																i0cbfdec812daf0ed(cx, fp.wrapping_add(37376), v756[0], v756[1], v761, v744[0], v744[1], v773.wrapping_sub(v774));
																break 'b160;
															}
														}
														v779 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v780 = bsl_r(v756, v779, v744);
														v781 = bic_r(v756, v736);
														(v743, v744) = (v781, v780);
														continue 'l138;
													} else {
														break 'b152;
													}
												} else {
													break 'b152;
												}
											}
											'b162: {
												v748 = ceq_r(v744, v470);
												v749 = and_r(v737, v748);
												v750 = any(&v749);
												if v750 {
													v783 = bsl_r(v749, v477, v744);
													(v792, v793, v794, v795, v796, v797) = (v749, v783, splat(v15 as u32), v736, v665, v735);
													'l161: loop {
														'b174: {
															v798 = any(&v792);
															if v798 {
																v805 = cne_r(v793, v470);
																v806 = and_r(v792, v805);
																v807 = any(&v806);
																if v807 {
																	'b180: {
																		v810 = fla((fp as u64).wrapping_add(13312), 80);
																		v811 = fla((fp as u64).wrapping_add(15872), 80);
																		v812 = (l64(a0)[first(&v806) & 7] as u64);
																		v814 = eq64(a0, splat64(v812 as u64));
																		v815 = bic_r(v806, v814);
																		v816 = any(&v815);
																		if v816 {
																			v819 = (fp as u64).wrapping_add(15872);
																			v820 = (fp as u64).wrapping_add(46080);
																			i6098d306b71ec322(cx, fp.wrapping_add(37376), v806[0], v806[1], a0[0], a0[1], a0[2], a0[3], v793[0], v793[1], v819.wrapping_sub(v820));
																			break 'b180;
																		} else {
																			v824 = (fp as u64).wrapping_add(15872);
																			v825 = (fp as u64).wrapping_add(46080);
																			i0cbfdec812daf0ed(cx, fp.wrapping_add(37376), v806[0], v806[1], v812, v793[0], v793[1], v824.wrapping_sub(v825));
																			break 'b180;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v806, 80);
																	v831 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v832 = bsl_r(v806, v831, v794);
																	v833 = ibdef143e38c1715e(cx, fp.wrapping_add(37376), v806[0], v806[1], v810[0], v810[1], v810[2], v810[3]);
																	(v835, v836, v837, v838, v839) = (v806, 0u32, v795, v796, v797);
																	'l184: loop {
																		'b192: {
																			v840 = any(&v835);
																			if v840 {
																				v849 = clt_r(splat(v836 as u32), v833);
																				v850 = and_r(v835, v849);
																				v851 = any(&v850);
																				if v851 {
																					'b198: {
																						v855 = ne64(v621, splat64(0u64 as u64));
																						v856 = and_r(v850, v855);
																						v857 = any(&v856);
																						if v857 {
																							{ let mut b = bits(&v856); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b198;
																						} else {
																							break 'b198;
																						}
																					}
																					'b204: {
																						v864 = { let c0: R<2> = splat(v836 as u32); i4e6d897132c698f8(cx, fp.wrapping_add(37376), v850[0], v850[1], a0[0], a0[1], a0[2], a0[3], v810[0], v810[1], v810[2], v810[3], c0[0], c0[1]) };
																						v865 = ceq_r(v864, splat(4294967295u32 as u32));
																						v867 = orr_r(v865, cge_r(v864, v492));
																						v868 = v867;
																						v869 = bic_r(v850, v868);
																						v870 = any(&v869);
																						if v870 {
																							v872 = i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v869[0], v869[1], a0[0], a0[1], a0[2], a0[3], v832[0], v832[1], v864[0], v864[1]);
																							v874 = bsl_r(v869, ceq_r(v872, R([vdupq_n_u32(0); 2])), v867);
																							v877 = v874;
																							break 'b204;
																						} else {
																							v877 = v867;
																							break 'b204;
																						}
																					}
																					'b210: {
																						v878 = v877;
																						v879 = bic_r(v850, v878);
																						v880 = any(&v879);
																						if v880 {
																							v882 = i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v879[0], v879[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], v864[0], v864[1]);
																							v884 = bsl_r(v879, ceq_r(v882, R([vdupq_n_u32(0); 2])), v877);
																							v887 = v884;
																							break 'b210;
																						} else {
																							v887 = v877;
																							break 'b210;
																						}
																					}
																					'b218: {
																						v888 = v887;
																						v889 = bic_r(v850, v888);
																						v890 = any(&v889);
																						if v890 {
																							v892 = i3663aba74405b7ba(cx, fp.wrapping_add(37376), v889[0], v889[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v864[0], v864[1], (-1i64 as i32));
																							v894 = bsl_r(v889, ceq_r(v892, R([vdupq_n_u32(0); 2])), v887);
																							v897 = v894;
																							break 'b218;
																						} else {
																							v897 = v887;
																							break 'b218;
																						}
																					}
																					'b225: {
																						v898 = v897;
																						v899 = and_r(v850, v898);
																						v900 = bic_r(v850, v899);
																						v901 = bic_r(v900, v837);
																						v902 = any(&v901);
																						if v902 {
																							v904 = i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v901[0], v901[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v864[0], v864[1], v506[0], v506[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v838[0], v838[1]);
																							v905 = bsl_r(v901, v904, v838);
																							if a3 {
																								v914 = bsl_r(v901, v904, v839);
																								v915 = orr_r(v837, v901);
																								(v908, v909, v910) = (v915, v905, v914);
																								break 'b225;
																							} else {
																								(v908, v909, v910) = (v837, v905, v839);
																								break 'b225;
																							}
																						} else {
																							(v908, v909, v910) = (v837, v838, v839);
																							break 'b225;
																						}
																					}
																					v911 = bic_r(v850, v908);
																					v912 = any(&v911);
																					if v912 {
																						v918 = v836.wrapping_add(1u32);
																						(v835, v836, v837, v838, v839) = (v911, v918, v908, v909, v910);
																						continue 'l184;
																					} else {
																						(v842, v843, v844) = (v908, v909, v910);
																						break 'b192;
																					}
																				} else {
																					(v842, v843, v844) = (v837, v838, v839);
																					break 'b192;
																				}
																			} else {
																				(v842, v843, v844) = (v837, v838, v839);
																				break 'b192;
																			}
																		}
																		v845 = bic_r(v806, v842);
																		v846 = bsl_r(v845, v832, v793);
																		(v792, v793, v794, v795, v796, v797) = (v845, v846, v832, v842, v843, v844);
																		continue 'l161;
																	}
																} else {
																	break 'b174;
																}
															} else {
																break 'b174;
															}
														}
														v800 = bic_r(v749, v795);
														v801 = bsl_r(v800, v796, v797);
														v802 = orr_r(v795, v800);
														(v786, v787, v788) = (v802, v796, v801);
														break 'b162;
													}
												} else {
													(v786, v787, v788) = (v736, v665, v735);
													break 'b162;
												}
											}
											v789 = bic_r(v737, v786);
											v790 = any(&v789);
											if v790 {
												(v923, v924, v925, v926, v927) = (v789, 0u32, v786, v787, v788);
												'l175: loop {
													'b183: {
														v928 = any(&v923);
														if v928 {
															v937 = clt_r(splat(v924 as u32), v492);
															v938 = and_r(v923, v937);
															v939 = any(&v938);
															if v939 {
																'b189: {
																	v943 = ne64(v621, splat64(0u64 as u64));
																	v944 = and_r(v938, v943);
																	v945 = any(&v944);
																	if v945 {
																		{ let mut b = bits(&v944); if b != 0 { let a = l64(add64(v621, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b189;
																	} else {
																		break 'b189;
																	}
																}
																'b197: {
																	v952 = { let c0: R<2> = splat(v924 as u32); i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v938[0], v938[1], a0[0], a0[1], a0[2], a0[3], v470[0], v470[1], c0[0], c0[1]) };
																	v953 = ceq_r(v952, R([vdupq_n_u32(0); 2]));
																	v954 = v953;
																	v955 = bic_r(v938, v954);
																	v956 = any(&v955);
																	if v956 {
																		v958 = { let c0: R<2> = splat(v924 as u32); i941aa7cf90b2bc34(cx, fp.wrapping_add(37376), v955[0], v955[1], a0[0], a0[1], a0[2], a0[3], v477[0], v477[1], c0[0], c0[1]) };
																		v959 = bsl_r(v955, v958, v953);
																		v962 = v959;
																		break 'b197;
																	} else {
																		v962 = v953;
																		break 'b197;
																	}
																}
																'b203: {
																	v963 = v962;
																	v964 = bic_r(v938, v963);
																	v965 = any(&v964);
																	if v965 {
																		v967 = { let c0: R<2> = splat(v924 as u32); i3b9f2007c8f3832c(cx, fp.wrapping_add(37376), v964[0], v964[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], v470[0], v470[1], c0[0], c0[1]) };
																		v969 = bsl_r(v964, ceq_r(v967, R([vdupq_n_u32(0); 2])), v962);
																		v972 = v969;
																		break 'b203;
																	} else {
																		v972 = v962;
																		break 'b203;
																	}
																}
																'b209: {
																	v973 = v972;
																	v974 = bic_r(v938, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = { let c0: R<2> = splat(v924 as u32); i3663aba74405b7ba(cx, fp.wrapping_add(37376), v974[0], v974[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v40[0], v40[1], c0[0], c0[1], (-1i64 as i32)) };
																		v979 = bsl_r(v974, ceq_r(v977, R([vdupq_n_u32(0); 2])), v972);
																		v982 = v979;
																		break 'b209;
																	} else {
																		v982 = v972;
																		break 'b209;
																	}
																}
																'b217: {
																	v983 = v982;
																	v984 = and_r(v938, v983);
																	v985 = bic_r(v938, v984);
																	v986 = bic_r(v985, v925);
																	v987 = any(&v986);
																	if v987 {
																		v989 = { let c0: R<2> = splat(v924 as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(37376), v986[0], v986[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], v506[0], v506[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], v926[0], v926[1]) };
																		v990 = bsl_r(v986, v989, v926);
																		if a3 {
																			v999 = bsl_r(v986, v989, v927);
																			v1000 = orr_r(v925, v986);
																			(v993, v994, v995) = (v1000, v990, v999);
																			break 'b217;
																		} else {
																			(v993, v994, v995) = (v925, v990, v927);
																			break 'b217;
																		}
																	} else {
																		(v993, v994, v995) = (v925, v926, v927);
																		break 'b217;
																	}
																}
																v996 = bic_r(v938, v993);
																v997 = any(&v996);
																if v997 {
																	v1003 = v924.wrapping_add(1u32);
																	(v923, v924, v925, v926, v927) = (v996, v1003, v993, v994, v995);
																	continue 'l175;
																} else {
																	(v930, v931, v932) = (v993, v994, v995);
																	break 'b183;
																}
															} else {
																(v930, v931, v932) = (v925, v926, v927);
																break 'b183;
															}
														} else {
															(v930, v931, v932) = (v925, v926, v927);
															break 'b183;
														}
													}
													v933 = bic_r(v789, v930);
													v934 = bsl_r(v933, v931, v932);
													v60 = v934;
													break 'b5;
												}
											} else {
												v60 = v788;
												break 'b5;
											}
										}
									} else {
										v60 = v735;
										break 'b5;
									}
								} else {
									v60 = v666;
									break 'b5;
								}
							}
						} else {
							v60 = v539;
							break 'b5;
						}
					} else {
						v60 = v457;
						break 'b5;
					}
				} else {
					v60 = v361;
					break 'b5;
				}
			} else {
				v60 = v91;
				break 'b5;
			}
		} else {
			v60 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v60;
}

/// `probe_of_words`, called.
pub(super) unsafe extern "C" fn i338b0d4be2101df1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v30: R<4>;
	let mut v50: u32;
	v0 = k;
	v11 = fla((fp as u64).wrapping_add(6656), 368);
	v12 = (fp as u64).wrapping_add(6656);
	v13 = (fp as u64).wrapping_add(60416);
	i36ab32d4124624fa(cx, fp.wrapping_add(42496), v0[0], v0[1], a0, a1[0], a1[1], v12.wrapping_sub(v13));
	v17 = ld_u64(((fp as u64).wrapping_add(6656).wrapping_add(280u64)) as *const u8, iota(0), 368);
	v18 = fla((fp as u64).wrapping_add(6960), 368);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(6960)).wrapping_add(j as u64 * 368)) as *mut u8);
	v20 = fla((fp as u64).wrapping_add(6832), 368);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(6832)).wrapping_add(j as u64 * 368)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(6956), 368);
	stj_u32(v0, a3, |j| (((fp as u64).wrapping_add(6956)).wrapping_add(j as u64 * 368)) as *mut u8);
	(v25, v26, v27) = (v0, 0u32, v17);
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v35 = clt_r(splat(v26 as u32), a4);
				v36 = and_r(v25, v35);
				v37 = any(&v36);
				if v37 {
					v40 = fla((fp as u64).wrapping_add(6936), 368);
					v41 = (v26 as u64);
					v45 = orr_r(v27, splat64(v41.wrapping_shl(((4u32.wrapping_mul(v26) as u64)) as u32) as u64));
					stj_u64(v36, v45, |j| (((fp as u64).wrapping_add(6936)).wrapping_add(j as u64 * 368)) as *mut u8);
					v47 = bsl_w(v36, v45, v27);
					if v37 {
						v50 = v26.wrapping_add(1u32);
						(v25, v26, v27) = (v36, v50, v47);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v30 = fla((fp as u64).wrapping_add(30720), 368);
		cpyb((fp as u64).wrapping_add(30720).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `uglycl_gate_run_items`'s chunk of every lane.
pub(super) unsafe fn i33ca5298f5236d17(cx: Cx) {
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
	i67bdde528e1c8a24(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_gate_lowest_inner`, called.
pub(super) unsafe extern "C" fn i33e456a2ed8d56b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u32;
	let mut v73: bool;
	let mut v80: bool;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: u64;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7936);
	v48 = (fp as u64).wrapping_add(37888);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20992), v5[0], v5[1], v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7936), 176);
	v52 = (l64(v51)[first(&v5) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(20992), v5[0], v5[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20992), v5[0], v5[1], v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v72 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v73 = (v72 != 0u32);
			if v73 {
				v80 = v73;
				break 'b5;
			} else {
				v77 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 0u32);
				v80 = v78;
				break 'b5;
			}
		}
		if v80 {
			return ;
		} else {
			v85 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v90 = (((v69.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v85, splat(v90 as u32));
			v93 = and_r(v5, v92);
			v94 = bic_r(v5, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v99 = ifb64803d849ff25c(cx, fp.wrapping_add(20992), v94[0], v94[1], v47, v98);
				v100 = mul_r(splat(8u32 as u32), v85);
				v103 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v100, splat(5u32 as u32))));
				v106 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v94, v103), 1);
				v108 = ceq_r(v106, splat(1u32 as u32));
				v109 = and_r(v94, v108);
				v110 = any(&v109);
				if v110 {
					v113 = v99.wrapping_add(372u64);
					v116 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v100, splat(4u32 as u32))));
					v119 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v109, v116), 1);
					{ let b = bits(&v109); let xs = words2(sub_r(splat(4294967295u32 as u32), v119)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v113 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `text_utf8`, called.
pub(super) unsafe extern "C" fn i3491e5962a2801ae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32, a1: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `wv_holds`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i34b578320b5fde28(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v2: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v2 = k;
		v17 = { let c0: R<2> = add_r(a5, splat(32u32 as u32)); i38f03686aebf9f29(cx, fp.wrapping_add(3072), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
		v19 = { let c0: R<2> = add_r(a5, splat(48u32 as u32)); i38f03686aebf9f29(cx, fp.wrapping_add(3072), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], c0[0], c0[1]) };
		v23 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `clif_f16_first_child`, called.
pub(super) unsafe extern "C" fn i34d51e030958f722(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = id1a837e201567824(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `enc_dict_limit`, called.
pub(super) unsafe extern "C" fn i34e18368437e55cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `ch_fn_entries`, called.
pub(super) unsafe extern "C" fn i3521eb8eef8b5812(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v19 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1));
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			v25 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v23.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
			(v31, v32) = (1u32, v25);
			'l3: loop {
				'b9: {
					v38 = lda_u32(add64(a0, cat_w(add_r(v19, splat(4u32.wrapping_mul(1u32.wrapping_add(v31)) as u32)), R([vdupq_n_u32(0); 2]))), v0);
					v39 = cne_r(v38, splat(0u32 as u32));
					v41 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v38.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
					v44 = and_r(v39, cgt_r(v41, v32));
					v45 = and_r(v0, v44);
					v46 = bsl_r(v45, v41, v32);
					v47 = any(&v0);
					if v47 {
						v51 = v31.wrapping_add(1u32);
						if v47 {
							if ((v51 < 3u32)) {
								(v31, v32) = (v51, v46);
								continue 'l3;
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
				v49 = add_r(v46, splat(1u32 as u32));
				v29 = v49;
				break 'b4;
			}
		} else {
			v27 = i6264ad38ec2128f4(cx, fp.wrapping_add(0), v0[0], v0[1], v12, a1[0], a1[1]);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `ch_next_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i352a785d5b7bb86e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v28: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 368);
			v20 = fla((fp as u64).wrapping_add(20736), 368);
			v21 = (fp as u64).wrapping_add(20736);
			v22 = (fp as u64).wrapping_add(64512);
			ife57c07d947a6150(cx, fp.wrapping_add(33792), v1[0], v1[1], a0, v15, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v21.wrapping_sub(v22));
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20736), &v1, 368);
			v26 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(33792), v1[0], v1[1], v19[0], v19[1], v19[2], v19[3]);
			(v30, v31, v32, v33, v34) = (v1, v26, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v35 = any(&v30);
				if v35 {
					v38 = cne_r(v31, splat(4294967295u32 as u32));
					v39 = and_r(v30, v38);
					v40 = any(&v39);
					if v40 {
						'b11: {
							v43 = { let c0: R<2> = splat(v15 as u32); let c1: R<2> = splat(2u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(33792), v39[0], v39[1], a0, c0[0], c0[1], v31[0], v31[1], c1[0], c1[1]) };
							v44 = { let c0: R<2> = splat(v15 as u32); let c1: R<2> = splat(3u32 as u32); if2696be006aa24a7(cx, fp.wrapping_add(33792), v39[0], v39[1], a0, c0[0], c0[1], v31[0], v31[1], c1[0], c1[1]) };
							v45 = ceq_r(a3, R([vdupq_n_u32(0); 2]));
							v46 = v45;
							v47 = and_r(v39, v46);
							v48 = any(&v47);
							if v48 {
								v51 = lt64s(a4, v43);
								v52 = eq64(a4, v43);
								v57 = bsl_r(v47, ceq_r(orr_r(v51, and_r(v52, lt64s(a5, v44))), R([vdupq_n_u32(0); 2])), v45);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v45;
								break 'b11;
							}
						}
						'b16: {
							v61 = v60;
							v62 = and_r(v39, v61);
							v63 = bic_r(v39, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v66 = ceq_r(v32, splat(4294967295u32 as u32));
									v67 = v66;
									v68 = bic_r(v63, v67);
									v69 = any(&v68);
									if v69 {
										v76 = lt64s(v43, v33);
										v77 = eq64(v43, v33);
										v81 = bsl_r(v68, orr_r(v76, and_r(v77, lt64s(v44, v34))), v66);
										v84 = v81;
										break 'b17;
									} else {
										v84 = v66;
										break 'b17;
									}
								}
								v85 = v84;
								v86 = and_r(v63, v85);
								v87 = bsl_r(v86, v31, v32);
								v88 = bsl_w(v86, v43, v33);
								v89 = bsl_w(v86, v44, v34);
								(v72, v73, v74) = (v87, v88, v89);
								break 'b16;
							} else {
								(v72, v73, v74) = (v32, v33, v34);
								break 'b16;
							}
						}
						if v40 {
							v91 = if2f5c24f6bbdbd58(cx, fp.wrapping_add(33792), v39[0], v39[1], v19[0], v19[1], v19[2], v19[3]);
							(v30, v31, v32, v33, v34) = (v39, v91, v72, v73, v74);
							continue 'l4;
						} else {
							v28 = v72;
							break 'b3;
						}
					} else {
						v28 = v32;
						break 'b3;
					}
				} else {
					v28 = v32;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

