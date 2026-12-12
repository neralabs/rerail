//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `intern_hash_inner`, called.
pub(super) unsafe extern "C" fn i7de4ebe11e7c5bbf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v8: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: R<4>;
	v8 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(54784);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(37888), v8[0], v8[1], v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v8) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(37888), v8[0], v8[1], a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(37888), v8[0], v8[1], v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v8, v105);
			v107 = bic_r(v8, v106);
			v108 = any(&v107);
			if v108 {
				'b12: {
					v110 = fla((fp as u64).wrapping_add(19968), 184);
					v111 = fla((fp as u64).wrapping_add(25856), 184);
					v112 = (fp as u64).wrapping_add(25856);
					v113 = (fp as u64).wrapping_add(51200);
					i288cb12c7893724d(cx, fp.wrapping_add(37888), v107[0], v107[1], v57, v72, v75, v112.wrapping_sub(v113));
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(25856), &v107, 184);
					v118 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v119 = ifb64803d849ff25c(cx, fp.wrapping_add(37888), v107[0], v107[1], v57, v118);
					v120 = (fp as u64).wrapping_add(31744);
					core::ptr::write_bytes((v120 as u64) as *mut u8, 0, 16);
					(((v120 as u64)) as *mut u64).write_unaligned(v119);
					v123 = (fp as u64).wrapping_add(31752);
					v125 = (((v119.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v123 as u64)) as *mut u32).write_unaligned(v125);
					v127 = fla((fp as u64).wrapping_add(32768), 56);
					v128 = fla((fp as u64).wrapping_add(34560), 56);
					v129 = (fp as u64).wrapping_add(34560);
					v130 = (fp as u64).wrapping_add(41472);
					i2d872f2fc9137513(cx, fp.wrapping_add(37888), v107[0], v107[1], v110[0], v110[1], v110[2], v110[3], v98[0], v98[1], v129.wrapping_sub(v130));
					v133 = add64(v127, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(32768).wrapping_add(0u64), iota(0), 56), at((fp as u64).wrapping_add(34560).wrapping_add(0u64), iota(0), 56), &v107, 24);
					v136 = add64(v127, splat64(24u64 as u64));
					cpy(at((fp as u64).wrapping_add(32768).wrapping_add(24u64), iota(0), 56), at((fp as u64).wrapping_add(34560).wrapping_add(24u64), iota(0), 56), &v107, 24);
					v140 = cne_r(ld_u8(((fp as u64).wrapping_add(34560).wrapping_add(48u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v142 = cne_r(ld_u8(((fp as u64).wrapping_add(34560).wrapping_add(49u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v144 = cne_r(ld_u8(((fp as u64).wrapping_add(34560).wrapping_add(50u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v145 = v140;
					v146 = and_r(v107, v145);
					v147 = any(&v146);
					if v147 {
						v150 = if25ced9e22381f2a(cx, fp.wrapping_add(37888), v146[0], v146[1], v127[0], v127[1], v127[2], v127[3]);
						v151 = { let c0: R<4> = splat64(v120 as u64); iab63aa5106118ed5(cx, fp.wrapping_add(37888), v146[0], v146[1], c0[0], c0[1], c0[2], c0[3], v127[0], v127[1], v127[2], v127[3], v150[0], v150[1], v150[2], v150[3]) };
						v152 = bsl_r(v146, v151, splat(0u32 as u32));
						v154 = ceq_r(v152, splat(4294967295u32 as u32));
						v155 = and_r(v146, v154);
						v156 = v142;
						v157 = bic_r(v155, v156);
						v159 = bsl_r(v155, bsl_r(v157, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v152);
						v162 = v159;
						break 'b12;
					} else {
						v162 = splat(0u32 as u32);
						break 'b12;
					}
				}
				'b15: {
					v163 = v144;
					v164 = and_r(v107, v163);
					v165 = any(&v164);
					if v165 {
						v167 = if25ced9e22381f2a(cx, fp.wrapping_add(37888), v164[0], v164[1], v136[0], v136[1], v136[2], v136[3]);
						v168 = { let c0: R<4> = splat64(v120 as u64); iab63aa5106118ed5(cx, fp.wrapping_add(37888), v164[0], v164[1], c0[0], c0[1], c0[2], c0[3], v136[0], v136[1], v136[2], v136[3], v167[0], v167[1], v167[2], v167[3]) };
						v169 = bsl_r(v164, v168, splat(0u32 as u32));
						v171 = ceq_r(v169, splat(4294967295u32 as u32));
						v172 = and_r(v164, v171);
						v173 = bsl_r(v172, splat(4294967295u32 as u32), v169);
						v176 = v173;
						break 'b15;
					} else {
						v176 = splat(0u32 as u32);
						break 'b15;
					}
				}
				v178 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v179 = ifb64803d849ff25c(cx, fp.wrapping_add(37888), v107[0], v107[1], v57, v178);
				v182 = add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(v98, R([vdupq_n_u32(0); 2]))));
				sta_u32_o(add64(splat64(v179 as u64), v182), v107, v162);
				sta_u32_o(add64(splat64(v179 as u64), add64(v182, splat64(4u64 as u64))), v107, v176);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `phase_ixopen`, called.
pub(super) unsafe extern "C" fn i7e14d6cd7b2b0da4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v74: R<4>;
	let mut v76: u64;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v84: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v117: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v102: u32;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v218: R<4>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v294: u32;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v272: R<2>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v29, v30, v31) = (v2, 0u32, v8);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = lda_u32(a2, v29);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = add64(a0, splat64(184u64 as u64));
				v42 = lda_u64(v41, v37);
				v43 = (l64(v42)[first(&v37) & 7] as u64);
				v44 = ia51eb65f00ffaab7(cx, fp.wrapping_add(19968), v37[0], v37[1], v43, a2[0], a2[1], a2[2], a2[3], v30);
				v45 = { let c0: R<4> = splat64(a1 as u64); let c1: R<2> = splat(v30 as u32); i4f9071272bdb08ca(cx, fp.wrapping_add(19968), v37[0], v37[1], c0[0], c0[1], c0[2], c0[3], a2[0], a2[1], a2[2], a2[3], c1[0], c1[1]) };
				v46 = (words2(v44)[first(&v37) & 7] as u32);
				v47 = ia24c94215107552e(cx, fp.wrapping_add(19968), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v46);
				v48 = add_r(v45, splat(0u32 as u32));
				{ let i = words2(v48); stj_u32(v37, v47, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v54, v55) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v56 = any(&v54);
						if v56 {
							v67 = clt_r(splat(v55 as u32), v47);
							v68 = and_r(v54, v67);
							v69 = any(&v68);
							if v69 {
								'b16: {
									v74 = add64(add64(splat64(a1 as u64), cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
									v76 = (2u32.wrapping_mul(v55) as u64);
									v77 = add64(v74, splat64(v76 as u64));
									v79 = ceq_r(v44, splat(4294967295u32 as u32));
									v80 = bic_r(v68, v79);
									v81 = any(&v80);
									if v81 {
										v84 = lda_u64(v41, v80);
										v91 = lda_u8(add64(v84, cat_w(add_r(add_r(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), splat(8u32 as u32)), splat(v55 as u32)), R([vdupq_n_u32(0); 2]))), v80);
										v93 = bsl_r(v80, v91, splat(v55 as u32));
										v96 = v93;
										break 'b16;
									} else {
										v96 = splat(v55 as u32);
										break 'b16;
									}
								}
								{ let i = words2(v45); stj_u16(v68, and_r(v96, splat(0xffff)), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64).wrapping_add((v76 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v99 = bic_r(v68, v31);
								v100 = any(&v99);
								if v100 {
									v102 = v55.wrapping_add(1u32);
									(v54, v55) = (v99, v102);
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
					'b19: {
						v58 = bic_r(v37, v31);
						v60 = lda_u32(add64(a2, splat64(4u64 as u64)), v58);
						v62 = cge_r(splat(v30 as u32), v60);
						v63 = and_r(v58, v62);
						v64 = any(&v63);
						if v64 {
							'b22: {
								v106 = ceq_r(v44, splat(4294967295u32 as u32));
								v107 = bic_r(v63, v106);
								v108 = any(&v107);
								if v108 {
									v117 = lda_u64(v41, v107);
									v122 = lda_u32(add64(v117, cat_w(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), R([vdupq_n_u32(0); 2]))), v107);
									v123 = bsl_r(v107, v122, splat(8u32 as u32));
									v126 = v123;
									break 'b22;
								} else {
									v126 = splat(8u32 as u32);
									break 'b22;
								}
							}
							'b30: {
								v129 = cne_r(and_r(v126, splat(2u32 as u32)), splat(0u32 as u32));
								v130 = and_r(v63, v129);
								v131 = bic_r(v63, v129);
								v132 = any(&v130);
								if v132 {
									v135 = lda_u32(add64(a2, splat64(24u64 as u64)), v130);
									v138 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v135, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
									v141 = v138;
									break 'b30;
								} else {
									v141 = splat(v13 as u32);
									break 'b30;
								}
							}
							v142 = bsl_r(v131, splat(0u32 as u32), v141);
							v145 = cne_r(and_r(v126, splat(4u32 as u32)), splat(0u32 as u32));
							v146 = and_r(v63, v145);
							v147 = bic_r(v63, v145);
							v148 = add64(a2, splat64(24u64 as u64));
							v149 = lda_u32(v148, v146);
							v150 = bsl_r(v147, splat(0u32 as u32), v149);
							v151 = lda_u32(v148, v63);
							v153 = { let c0: R<2> = mul_r(splat(4u32 as u32), v151); ia62b900859d25473(cx, fp.wrapping_add(19968), v63[0], v63[1], a3, 1u32, c0[0], c0[1], 8u32) };
							v155 = { let c0: R<2> = mul_r(splat(8u32 as u32), v142); ia62b900859d25473(cx, fp.wrapping_add(19968), v63[0], v63[1], a3, 1u32, c0[0], c0[1], 8u32) };
							v156 = ia62b900859d25473(cx, fp.wrapping_add(19968), v63[0], v63[1], a3, 1u32, v150[0], v150[1], 8u32);
							v157 = ceq_r(v153, splat(4294967295u32 as u32));
							v159 = orr_r(v157, ceq_r(v155, splat(4294967295u32 as u32)));
							v162 = orr_r(v159, ceq_r(v156, splat(4294967295u32 as u32)));
							v163 = and_r(v63, v162);
							v164 = orr_r(v31, v163);
							v165 = bic_r(v63, v164);
							v166 = any(&v165);
							if v166 {
								v168 = add_r(v45, splat(4u32 as u32));
								{ let i = words2(v168); stj_u32(v165, splat(2u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v172 = add_r(v45, splat(40u32 as u32));
								v173 = lda_u32(v148, v165);
								i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v165[0], v165[1], a1, v172[0], v172[1], v153[0], v153[1], v173[0], v173[1], 4u32);
								{ let c0: R<2> = add_r(v45, splat(56u32 as u32)); i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v165[0], v165[1], a1, c0[0], c0[1], v155[0], v155[1], v142[0], v142[1], 8u32) };
								{ let c0: R<2> = add_r(v45, splat(72u32 as u32)); i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v165[0], v165[1], a1, c0[0], c0[1], v156[0], v156[1], v150[0], v150[1], 1u32) };
								(v111, v112) = (v165, v164);
								break 'b19;
							} else {
								(v111, v112) = (v8, v164);
								break 'b19;
							}
						} else {
							(v111, v112) = (v8, v31);
							break 'b19;
						}
					}
					'b29: {
						v113 = bic_r(v58, v111);
						v114 = bic_r(v113, v112);
						v115 = any(&v114);
						if v115 {
							'b33: {
								v181 = ceq_r(v47, splat(1u32 as u32));
								v182 = v181;
								v183 = and_r(v114, v182);
								v184 = add64(a2, splat64(20u64 as u64));
								v185 = lda_u32(v184, v183);
								v186 = add_r(v185, splat(32u32 as u32));
								v189 = ld_u32(base_on(&v183, 0u64.wrapping_add((a1 as u64))), ix_on(v183, v186), 1);
								v191 = and_r(v181, ceq_r(v189, splat(1u32 as u32)));
								v192 = v191;
								v193 = and_r(v114, v192);
								v194 = any(&v193);
								if v194 {
									'b38: {
										v201 = lda_u32(v184, v193);
										v205 = ld_u16((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v193, v201), 1);
										v206 = v205;
										v208 = ceq_r(v44, splat(4294967295u32 as u32));
										v209 = bic_r(v193, v208);
										v210 = any(&v209);
										if v210 {
											v218 = lda_u64(v41, v209);
											v225 = lda_u8(add64(v218, cat_w(add_r(add_r(add_r(splat(64u32 as u32), mul_r(v44, splat(16u32 as u32))), splat(8u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v209);
											v227 = bsl_r(v209, v225, splat(0u32 as u32));
											v230 = v227;
											break 'b38;
										} else {
											v230 = splat(0u32 as u32);
											break 'b38;
										}
									}
									v232 = bsl_r(v193, ceq_r(v206, v230), v191);
									v213 = v232;
									break 'b33;
								} else {
									v213 = v191;
									break 'b33;
								}
							}
							'b41: {
								v214 = v213;
								v215 = and_r(v114, v214);
								v216 = any(&v215);
								if v216 {
									v234 = add_r(v45, splat(4u32 as u32));
									{ let i = words2(v234); stj_u32(v215, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v238 = orr_r(v111, v215);
									v241 = v238;
									break 'b41;
								} else {
									v241 = v111;
									break 'b41;
								}
							}
							v242 = bic_r(v114, v241);
							v243 = bic_r(v242, v112);
							v244 = any(&v243);
							if v244 {
								v246 = add64(a2, splat64(32u64 as u64));
								v247 = lda_u32(v246, v243);
								v250 = { let c0: R<2> = mul_r(splat(4u32 as u32), add_r(v247, splat(1u32 as u32))); ia62b900859d25473(cx, fp.wrapping_add(19968), v243[0], v243[1], a3, 1u32, c0[0], c0[1], 8u32) };
								v251 = add64(a2, splat64(24u64 as u64));
								v252 = lda_u32(v251, v243);
								v254 = cgt_r(v252, splat(1u32 as u32));
								v255 = and_r(v243, v254);
								v256 = bic_r(v243, v254);
								v257 = lda_u32(v251, v255);
								v260 = { let c0: R<2> = mul_r(splat(8u32 as u32), bsl_r(v256, splat(1u32 as u32), v257)); ia62b900859d25473(cx, fp.wrapping_add(19968), v243[0], v243[1], a3, 1u32, c0[0], c0[1], 8u32) };
								v261 = ceq_r(v250, splat(4294967295u32 as u32));
								v264 = orr_r(v261, ceq_r(v260, splat(4294967295u32 as u32)));
								v265 = and_r(v243, v264);
								v266 = orr_r(v112, v265);
								v267 = bic_r(v243, v241);
								v268 = bic_r(v267, v266);
								v269 = any(&v268);
								if v269 {
									v272 = add_r(v45, splat(24u32 as u32));
									v274 = add64(splat64(a1 as u64), cat_w(v272, R([vdupq_n_u32(0); 2])));
									v275 = lda_u32(v246, v268);
									{ let i = words2(v272); stj_u64(v268, cat_w(sub_r(v275, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v279 = add_r(v45, splat(32u32 as u32));
									v280 = lda_u32(v246, v268);
									{ let c0: R<2> = add_r(v280, splat(1u32 as u32)); i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v268[0], v268[1], a1, v279[0], v279[1], v250[0], v250[1], c0[0], c0[1], 4u32) };
									v283 = add_r(v45, splat(40u32 as u32));
									v284 = lda_u32(v251, v268);
									i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v268[0], v268[1], a1, v283[0], v283[1], v260[0], v260[1], v284[0], v284[1], 4u32);
									v286 = add_r(v45, splat(48u32 as u32));
									v287 = lda_u32(v251, v268);
									v289 = add_r(v260, mul_r(splat(4u32 as u32), v287));
									v290 = lda_u32(v251, v268);
									i073ab4f686fe2a4c(cx, fp.wrapping_add(19968), v268[0], v268[1], a1, v286[0], v286[1], v289[0], v289[1], v290[0], v290[1], 4u32);
									v197 = v266;
									break 'b29;
								} else {
									v197 = v266;
									break 'b29;
								}
							} else {
								v197 = v112;
								break 'b29;
							}
						} else {
							v197 = v112;
							break 'b29;
						}
					}
					v198 = bic_r(v37, v197);
					v199 = any(&v198);
					if v199 {
						v294 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v198, v294, v197);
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

/// `order_rank_items`'s chunk of every lane.
pub(super) unsafe fn i7e3af2d325131e5a(cx: Cx) {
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
	i34e5eebad725afc3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `state_owner`, called.
pub(super) unsafe extern "C" fn i7e59da1584ab7949(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: bool;
	let mut v42: bool;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v51: u32;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v52: R<2>;
	let mut v60: u32;
	let mut v63: bool;
	let mut v67: bool;
	let mut v70: bool;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = (a1 != 4294967295u32);
		if v14 {
			v42 = true;
			break 'b3;
		} else {
			v42 = v14;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v16, v17, v18, v19) = (a1, v6, 0u32, v13);
			'l6: loop {
				'b12: {
					v20 = (fp as u64).wrapping_add(9216);
					v21 = (fp as u64).wrapping_add(20992);
					i10cec5a8fecb85f6(cx, fp.wrapping_add(12288), v1[0], v1[1], a0, v16, v20.wrapping_sub(v21));
					v24 = fla((fp as u64).wrapping_add(9216), 80);
					v25 = (l64(v24)[first(&v1) & 7] as u64);
					core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
					v28 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v30 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v32 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v28)) {
						'b13: {
							if ((a2 < v30)) {
								v51 = v16;
								break 'b13;
							} else {
								v51 = 4294967295u32;
								break 'b13;
							}
						}
						v52 = orr_r(v17, v1);
						(v54, v55, v56) = (v52, v16, v51);
						break 'b12;
					} else {
						(v54, v55, v56) = (v17, v32, v19);
						break 'b12;
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v60 = v18.wrapping_add(1u32);
					if v58 {
						'b20: {
							v63 = (v55 != 4294967295u32);
							if v63 {
								v67 = if any(&v57) { ((v60 < 65u32)) } else { v63 };
								v70 = v67;
								break 'b20;
							} else {
								v70 = v63;
								break 'b20;
							}
						}
						if v70 {
							(v16, v17, v18, v19) = (v55, v54, v60, v56);
							continue 'l6;
						} else {
							(v35, v36) = (v54, v56);
							break 'b7;
						}
					} else {
						(v35, v36) = (v54, v56);
						break 'b7;
					}
				} else {
					(v35, v36) = (v54, v56);
					break 'b7;
				}
			}
		} else {
			(v35, v36) = (v6, v13);
			break 'b7;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `wv_run_get`, called.
pub(super) unsafe extern "C" fn i7e632db4c6eaaab7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = ldg_u32_o((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v12), 4);
	v17 = if29bf7ac1a461212(cx, fp.wrapping_add(16896), v0[0], v0[1], a0, v16[0], v16[1]);
	v19 = { let c0: R<2> = and_r(a3, splat(268435455u32 as u32)); i8cfc09f404f41556(cx, fp.wrapping_add(8704), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3], c0[0], c0[1], a4[0], a4[1]) };
	return v19;
}

/// `ch_rank_of`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i7e9fe13187aa627c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v6: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v101: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v176: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v148: R<2>;
	let mut v182: bool;
	let mut v194: bool;
	let mut v184: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v210: u64;
	let mut v211: u32;
	let mut v213: bool;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v216: u32;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v281: bool;
	let mut v229: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v308: u32;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v325: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v373: R<4>;
	let mut v376: R<4>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v385: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v387: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v370: R<2>;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v425: R<2>;
	let mut v426: u32;
	let mut v427: R<2>;
	let mut v421: R<2>;
	let mut v428: bool;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v537: R<2>;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v445: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v463: u32;
	let mut v464: R<2>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v482: u32;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v478: u32;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v512: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v510: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v534: u32;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	'b3: {
		v6 = k;
		v33 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a2, splat(0u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v34), 1);
		v39 = sx64(v37);
		v40 = add_r(a2, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v40), 1);
		v44 = cne_r(v43, splat(1u32 as u32));
		v45 = v44;
		v46 = bic_r(v6, v45);
		v47 = any(&v46);
		if v47 {
			v49 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(a6.0[r]); r += 1; } R(_o) };
			v51 = bsl_r(v46, cne_r(v49, splat(1u32 as u32)), v44);
			v54 = v51;
			break 'b3;
		} else {
			v54 = v44;
			break 'b3;
		}
	}
	'b7: {
		v58 = orr_r(v54, cne_r(a7, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(a5.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))));
		v62 = orr_r(v58, cge_r(add_r(a5, splat(1u32 as u32)), splat(16u32 as u32)));
		v63 = and_r(v6, v62);
		v64 = bic_r(v6, v63);
		v65 = any(&v64);
		if v65 {
			v68 = ceq_r(a6, splat(0u32 as u32));
			v69 = bic_r(v64, v68);
			v72 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vclzq_u32(and_r(a6, sub_r(splat(0u32 as u32), a6)).0[r]); r += 1; } R(_o) };
			v74 = bsl_r(v69, sub_r(splat(31u32 as u32), v72), splat(32u32 as u32));
			v75 = add_r(a2, splat(56u32 as u32));
			v77 = add_r(v75, mul_r(splat(8u32 as u32), v74));
			v80 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v64, v77), 1);
			v81 = fla((fp as u64).wrapping_add(9984), 384);
			v82 = fla((fp as u64).wrapping_add(96512), 384);
			v83 = (fp as u64).wrapping_add(96512);
			v84 = (fp as u64).wrapping_add(153088);
			v85 = v83.wrapping_sub(v84);
			i2b9ec4c6a092bf0a(cx, fp.wrapping_add(121344), v64[0], v64[1], a0, v33, 0u32, a3[0], a3[1], a3[2], a3[3], 1u32, a4[0], a4[1], a4[2], a4[3], v85);
			v87 = fla((fp as u64).wrapping_add(109056), 384);
			cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v64, 384);
			v89 = fla((fp as u64).wrapping_add(22272), 4);
			cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(96512), &v64, 384);
			v92 = i287fc33d2de4e71c(cx, fp.wrapping_add(89088), v64[0], v64[1], v81[0], v81[1], v81[2], v81[3]);
			(v97, v98, v99, v100) = (v64, v92, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v101 = any(&v97);
					if v101 {
						v113 = cne_r(v98, splat(4294967295u32 as u32));
						v114 = and_r(v97, v113);
						v115 = any(&v114);
						if v115 {
							'b17: {
								v118 = { let c0: R<2> = splat(v33 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(96768), v114[0], v114[1], a0, c0[0], c0[1], v98[0], v98[1], c1[0], c1[1]) };
								v119 = eq64(v118, v39);
								v120 = v119;
								v121 = and_r(v114, v120);
								v122 = any(&v121);
								if v122 {
									v125 = { let c0: R<2> = splat(v33 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(96768), v121[0], v121[1], a0, c0[0], c0[1], v98[0], v98[1], c1[0], c1[1]) };
									v127 = bsl_r(v121, ge64s(v125, splat64((0i64 as i64) as u64)), v119);
									v130 = v127;
									break 'b17;
								} else {
									v130 = v119;
									break 'b17;
								}
							}
							'b23: {
								v131 = v130;
								v132 = and_r(v114, v131);
								v133 = any(&v132);
								if v133 {
									v135 = i3cf827938b1bc2d3(cx, fp.wrapping_add(89088), v132[0], v132[1], a0, a1, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v98[0], v98[1], v80[0], v80[1], v80[2], v80[3]);
									v136 = bsl_r(v132, v135, v130);
									v139 = v136;
									break 'b23;
								} else {
									v139 = v130;
									break 'b23;
								}
							}
							v140 = v139;
							v141 = and_r(v114, v140);
							v143 = bsl_r(v141, add_r(v99, splat(1u32 as u32)), v99);
							v144 = bsl_r(v141, v98, v100);
							v145 = bic_r(v114, v63);
							v146 = any(&v145);
							if v146 {
								v148 = i287fc33d2de4e71c(cx, fp.wrapping_add(89088), v145[0], v145[1], v81[0], v81[1], v81[2], v81[3]);
								(v97, v98, v99, v100) = (v145, v148, v143, v144);
								continue 'l6;
							} else {
								(v103, v104) = (v143, v144);
								break 'b12;
							}
						} else {
							(v103, v104) = (v99, v100);
							break 'b12;
						}
					} else {
						(v103, v104) = (v99, v100);
						break 'b12;
					}
				}
				v106 = cne_r(v103, splat(1u32 as u32));
				v107 = and_r(v64, v106);
				v108 = orr_r(v63, v107);
				v109 = bic_r(v64, v108);
				v110 = any(&v109);
				if v110 {
					'b22: {
						v151 = { let c0: R<2> = splat(v33 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(96768), v109[0], v109[1], a0, c0[0], c0[1], v104[0], v104[1], c1[0], c1[1]) };
						v152 = i267563597462cdb0(cx, fp.wrapping_add(89088), v109[0], v109[1], a0, v33, v104[0], v104[1], 4u32);
						v154 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
						v156 = ne64(v152, splat64(((v154 as i64)) as u64));
						v157 = v156;
						v158 = bic_r(v109, v157);
						v159 = any(&v158);
						if v159 {
							v162 = i575ab57b8a03babc(cx, fp.wrapping_add(89088), v158[0], v158[1], a0, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v39[0], v39[1], v39[2], v39[3], v151[0], v151[1], v151[2], v151[3]);
							v164 = bsl_r(v158, cne_r(v162, splat(2u32 as u32)), v156);
							v167 = v164;
							break 'b22;
						} else {
							v167 = v156;
							break 'b22;
						}
					}
					v170 = orr_r(v167, ge64s(v151, splat64((64i64 as i64) as u64)));
					v171 = and_r(v109, v170);
					v172 = orr_r(v108, v171);
					v173 = bic_r(v109, v172);
					v174 = any(&v173);
					if v174 {
						v176 = i267563597462cdb0(cx, fp.wrapping_add(89088), v173[0], v173[1], a0, v33, v104[0], v104[1], 5u32);
						(v179, v180, v181) = (v173, 0u32, splat(4294967295u32 as u32));
						'l28: loop {
							'b33: {
								v182 = any(&v179);
								if v182 {
									'b34: {
										v194 = (v180 < 6u32);
										if v194 {
											v198 = bsl_r(v179, ceq_r(v181, splat(4294967295u32 as u32)), splat(if v194 { u32::MAX } else { 0 }));
											v201 = v198;
											break 'b34;
										} else {
											v201 = splat(if v194 { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v202 = v201;
									v203 = and_r(v179, v202);
									v204 = any(&v203);
									if v204 {
										'b45: {
											v210 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v180))) as u64)));
											v211 = (((v210 as u64)) as *const u32).read_unaligned();
											v213 = (((v211 as i64)) != (0i64 as i64));
											if v213 {
												v216 = (((v210 as u64)) as *const u32).read_unaligned();
												v219 = bsl_r(v203, eq64(splat64(((v216 as i64)) as u64), v176), splat(if v213 { u32::MAX } else { 0 }));
												v222 = v219;
												break 'b45;
											} else {
												v222 = splat(if v213 { u32::MAX } else { 0 });
												break 'b45;
											}
										}
										v223 = v222;
										v224 = and_r(v203, v223);
										v225 = bsl_r(v224, splat(v180 as u32), v181);
										v226 = bic_r(v203, v172);
										v227 = any(&v226);
										if v227 {
											v229 = v180.wrapping_add(1u32);
											(v179, v180, v181) = (v226, v229, v225);
											continue 'l28;
										} else {
											v184 = v225;
											break 'b33;
										}
									} else {
										v184 = v181;
										break 'b33;
									}
								} else {
									v184 = v181;
									break 'b33;
								}
							}
							v185 = clt_r(v184, splat(2u32 as u32));
							v188 = orr_r(v185, cgt_r(v184, splat(5u32 as u32)));
							v189 = and_r(v173, v188);
							v190 = orr_r(v172, v189);
							v191 = bic_r(v173, v190);
							v192 = any(&v191);
							if v192 {
								v232 = fla((fp as u64).wrapping_add(35072), 8);
								v233 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(0u32 as u32); ief193da2587506fd(cx, fp.wrapping_add(89088), v191[0], v191[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v104[0], v104[1], c2[0], c2[1], v232[0], v232[1], v232[2], v232[3]) };
								v234 = fla((fp as u64).wrapping_add(35328), 8);
								v235 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(1u32 as u32); ief193da2587506fd(cx, fp.wrapping_add(89088), v191[0], v191[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v104[0], v104[1], c2[0], c2[1], v234[0], v234[1], v234[2], v234[3]) };
								v236 = cne_r(v233, splat(1u32 as u32));
								v239 = orr_r(v236, cne_r(v235, splat(1u32 as u32)));
								v240 = and_r(v191, v239);
								v241 = orr_r(v190, v240);
								v242 = bic_r(v191, v241);
								v243 = any(&v242);
								if v243 {
									v246 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v247 = eq64(v246, v80);
									v248 = v247;
									v249 = and_r(v242, v248);
									v250 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v253 = and_r(v247, ne64(v250, v80));
									v254 = and_r(v242, v253);
									v255 = bic_r(v242, v253);
									v256 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v257 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v258 = eq64(v257, v80);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v264 = and_r(v258, ne64(v261, v80));
									v265 = and_r(v255, v264);
									v266 = bic_r(v255, v264);
									v267 = bsl_r(v265, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									v268 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v269 = bsl_w(v265, v268, v256);
									v270 = orr_r(v241, v266);
									v271 = bic_r(v242, v270);
									v272 = any(&v271);
									if v272 {
										(v277, v278, v279, v280) = (v271, 0u32, splat(0u32 as u32), v270);
										'l46: loop {
											'b53: {
												v281 = any(&v277);
												if v281 {
													v289 = clt_r(splat(v278 as u32), a5);
													v290 = and_r(v277, v289);
													v291 = any(&v290);
													if v291 {
														v294 = 8u32.wrapping_mul(v278);
														v295 = add_r(v75, splat(v294 as u32));
														v298 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v290, v295), 1);
														v300 = eq64(v298, v269);
														v301 = and_r(v290, v300);
														v302 = bsl_r(v301, splat(0u32 as u32), v279);
														v303 = orr_r(v280, v301);
														v304 = bic_r(v290, v303);
														v305 = any(&v304);
														if v305 {
															v308 = v278.wrapping_add(1u32);
															(v277, v278, v279, v280) = (v304, v308, v302, v303);
															continue 'l46;
														} else {
															(v283, v284) = (v303, v302);
															break 'b53;
														}
													} else {
														(v283, v284) = (v280, v279);
														break 'b53;
													}
												} else {
													(v283, v284) = (v280, v279);
													break 'b53;
												}
											}
											v285 = bic_r(v271, v283);
											v286 = any(&v285);
											if v286 {
												v311 = fla((fp as u64).wrapping_add(37120), 384);
												i2b9ec4c6a092bf0a(cx, fp.wrapping_add(121344), v285[0], v285[1], a0, v33, 0u32, a3[0], a3[1], a3[2], a3[3], 1u32, a4[0], a4[1], a4[2], a4[3], v85);
												cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v285, 384);
												v314 = fla((fp as u64).wrapping_add(49408), 4);
												cpyb((fp as u64).wrapping_add(37120), (fp as u64).wrapping_add(96512), &v285, 384);
												v317 = i287fc33d2de4e71c(cx, fp.wrapping_add(89088), v285[0], v285[1], v311[0], v311[1], v311[2], v311[3]);
												(v320, v321, v322) = (v285, v317, splat(if false { u32::MAX } else { 0 }));
												'l58: loop {
													'b63: {
														v323 = any(&v320);
														if v323 {
															v334 = cne_r(v321, splat(4294967295u32 as u32));
															v337 = and_r(v334, ceq_r(v322, R([vdupq_n_u32(0); 2])));
															v338 = and_r(v320, v337);
															v339 = any(&v338);
															if v339 {
																'b68: {
																	v342 = { let c0: R<2> = splat(v33 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(96768), v338[0], v338[1], a0, c0[0], c0[1], v321[0], v321[1], c1[0], c1[1]) };
																	v343 = eq64(v342, v39);
																	v344 = v343;
																	v345 = and_r(v338, v344);
																	v346 = any(&v345);
																	if v346 {
																		v349 = { let c0: R<2> = splat(v33 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(96768), v345[0], v345[1], a0, c0[0], c0[1], v321[0], v321[1], c1[0], c1[1]) };
																		v351 = bsl_r(v345, ge64s(v349, splat64((0i64 as i64) as u64)), v343);
																		v354 = v351;
																		break 'b68;
																	} else {
																		v354 = v343;
																		break 'b68;
																	}
																}
																'b74: {
																	v356 = and_r(v354, cne_r(v321, v104));
																	v357 = v356;
																	v358 = and_r(v338, v357);
																	v359 = any(&v358);
																	if v359 {
																		v361 = i35042b0416157b7f(cx, fp.wrapping_add(89088), v358[0], v358[1], a0, a1, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v321[0], v321[1], v269[0], v269[1], v269[2], v269[3]);
																		v362 = bsl_r(v358, v361, v356);
																		v365 = v362;
																		break 'b74;
																	} else {
																		v365 = v356;
																		break 'b74;
																	}
																}
																v366 = bsl_r(v338, v365, v322);
																v367 = bic_r(v338, v283);
																v368 = any(&v367);
																if v368 {
																	v370 = i287fc33d2de4e71c(cx, fp.wrapping_add(89088), v367[0], v367[1], v311[0], v311[1], v311[2], v311[3]);
																	(v320, v321, v322) = (v367, v370, v366);
																	continue 'l58;
																} else {
																	v325 = v366;
																	break 'b63;
																}
															} else {
																v325 = v322;
																break 'b63;
															}
														} else {
															v325 = v322;
															break 'b63;
														}
													}
													v327 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
													v328 = and_r(v285, v327);
													v329 = bsl_r(v328, splat(0u32 as u32), v284);
													v330 = orr_r(v283, v328);
													v331 = bic_r(v285, v330);
													v332 = any(&v331);
													if v332 {
														v373 = fla((fp as u64).wrapping_add(61952), 384);
														i2b9ec4c6a092bf0a(cx, fp.wrapping_add(121344), v331[0], v331[1], a0, v33, 0u32, a3[0], a3[1], a3[2], a3[3], 1u32, a4[0], a4[1], a4[2], a4[3], v85);
														cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v331, 384);
														v376 = fla((fp as u64).wrapping_add(74240), 4);
														cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(96512), &v331, 384);
														v379 = i287fc33d2de4e71c(cx, fp.wrapping_add(89088), v331[0], v331[1], v373[0], v373[1], v373[2], v373[3]);
														(v382, v383, v384) = (v331, v379, a5);
														'l69: loop {
															'b77: {
																v385 = any(&v382);
																if v385 {
																	v390 = cne_r(v383, splat(4294967295u32 as u32));
																	v391 = and_r(v382, v390);
																	v392 = any(&v391);
																	if v392 {
																		'b84: {
																			v395 = { let c0: R<2> = splat(v33 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(96768), v391[0], v391[1], a0, c0[0], c0[1], v383[0], v383[1], c1[0], c1[1]) };
																			v396 = ne64(v395, v39);
																			v397 = v396;
																			v398 = bic_r(v391, v397);
																			v399 = any(&v398);
																			if v399 {
																				v402 = { let c0: R<2> = splat(v33 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(96768), v398[0], v398[1], a0, c0[0], c0[1], v383[0], v383[1], c1[0], c1[1]) };
																				v404 = bsl_r(v398, lt64s(v402, splat64((0i64 as i64) as u64)), v396);
																				v407 = v404;
																				break 'b84;
																			} else {
																				v407 = v396;
																				break 'b84;
																			}
																		}
																		'b90: {
																			v410 = orr_r(v407, ceq_r(v383, v104));
																			v411 = and_r(v391, v410);
																			v412 = bic_r(v391, v411);
																			v413 = bic_r(v412, v330);
																			v414 = any(&v413);
																			if v414 {
																				v416 = i267563597462cdb0(cx, fp.wrapping_add(89088), v413[0], v413[1], a0, v33, v383[0], v383[1], 4u32);
																				v417 = { let c0: R<2> = splat(v33 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(96768), v413[0], v413[1], a0, c0[0], c0[1], v383[0], v383[1], c1[0], c1[1]) };
																				v418 = i575ab57b8a03babc(cx, fp.wrapping_add(89088), v413[0], v413[1], a0, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v39[0], v39[1], v39[2], v39[3], v417[0], v417[1], v417[2], v417[3]);
																				(v425, v426, v427) = (v413, 0u32, v384);
																				'l89: loop {
																					v428 = any(&v425);
																					if v428 {
																						v431 = clt_r(splat(v426 as u32), v418);
																						v432 = and_r(v425, v431);
																						v433 = any(&v432);
																						if v433 {
																							v436 = fla((fp as u64).wrapping_add(87552), 8);
																							v437 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v426 as u32); ief193da2587506fd(cx, fp.wrapping_add(89088), v432[0], v432[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v383[0], v383[1], c2[0], c2[1], v436[0], v436[1], v436[2], v436[3]) };
																							(v440, v441, v442) = (v432, 0u32, splat(if false { u32::MAX } else { 0 }));
																							'l97: loop {
																								'b102: {
																									v443 = any(&v440);
																									if v443 {
																										v453 = clt_r(splat(v441 as u32), a5);
																										v454 = and_r(v440, v453);
																										v455 = any(&v454);
																										if v455 {
																											'b107: {
																												v458 = v442;
																												v459 = bic_r(v454, v458);
																												v460 = any(&v459);
																												if v460 {
																													v463 = 8u32.wrapping_mul(v441);
																													v464 = add_r(v75, splat(v463 as u32));
																													v467 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v459, v464), 1);
																													v468 = ld64n((fp as u64).wrapping_add(87552) as u64);
																													v470 = bsl_r(v459, eq64(v467, v468), v442);
																													v473 = v470;
																													break 'b107;
																												} else {
																													v473 = v442;
																													break 'b107;
																												}
																											}
																											v474 = bsl_r(v454, v473, v442);
																											v475 = bic_r(v454, v330);
																											v476 = any(&v475);
																											if v476 {
																												v478 = v441.wrapping_add(1u32);
																												(v440, v441, v442) = (v475, v478, v474);
																												continue 'l97;
																											} else {
																												v445 = v474;
																												break 'b102;
																											}
																										} else {
																											v445 = v442;
																											break 'b102;
																										}
																									} else {
																										v445 = v442;
																										break 'b102;
																									}
																								}
																								'b108: {
																									v446 = bic_r(v432, v330);
																									v447 = ceq_r(v437, splat(6u32 as u32));
																									v448 = v447;
																									v449 = and_r(v446, v448);
																									v450 = any(&v449);
																									if v450 {
																										v482 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
																										v485 = bsl_r(v449, eq64(v416, splat64(((v482 as i64)) as u64)), v447);
																										v488 = v485;
																										break 'b108;
																									} else {
																										v488 = v447;
																										break 'b108;
																									}
																								}
																								'b115: {
																									v489 = v488;
																									v490 = and_r(v446, v489);
																									v491 = bic_r(v446, v489);
																									v493 = bsl_r(v490, add_r(v427, splat(1u32 as u32)), v427);
																									v494 = any(&v491);
																									if v494 {
																										'b116: {
																											v496 = ceq_r(v437, splat(1u32 as u32));
																											v497 = v496;
																											v498 = and_r(v491, v497);
																											v499 = ld64n((fp as u64).wrapping_add(87552) as u64);
																											v501 = and_r(v496, ne64(v499, v269));
																											v503 = and_r(v501, ceq_r(v445, R([vdupq_n_u32(0); 2])));
																											v504 = v503;
																											v505 = and_r(v491, v504);
																											v506 = any(&v505);
																											if v506 {
																												v512 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v513 = i35042b0416157b7f(cx, fp.wrapping_add(89088), v505[0], v505[1], a0, a1, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v383[0], v383[1], v512[0], v512[1], v512[2], v512[3]);
																												v514 = bsl_r(v505, v513, v503);
																												v517 = v514;
																												break 'b116;
																											} else {
																												v517 = v503;
																												break 'b116;
																											}
																										}
																										'b121: {
																											v518 = v517;
																											v519 = and_r(v491, v518);
																											v520 = any(&v519);
																											if v520 {
																												v522 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v523 = i67ff7a58ad283a10(cx, fp.wrapping_add(89088), v519[0], v519[1], a0, a1, a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], v39[0], v39[1], v39[2], v39[3], v104[0], v104[1], v383[0], v383[1], v426, v522[0], v522[1], v522[2], v522[3]);
																												v525 = bsl_r(v519, ceq_r(v523, R([vdupq_n_u32(0); 2])), v517);
																												v528 = v525;
																												break 'b121;
																											} else {
																												v528 = v517;
																												break 'b121;
																											}
																										}
																										v529 = v528;
																										v530 = and_r(v491, v529);
																										v532 = bsl_r(v530, add_r(v493, splat(1u32 as u32)), v493);
																										v509 = v532;
																										break 'b115;
																									} else {
																										v509 = v493;
																										break 'b115;
																									}
																								}
																								v510 = any(&v446);
																								if v510 {
																									v534 = v426.wrapping_add(1u32);
																									(v425, v426, v427) = (v446, v534, v509);
																									continue 'l89;
																								} else {
																									v421 = v509;
																									break 'b90;
																								}
																							}
																						} else {
																							v421 = v427;
																							break 'b90;
																						}
																					} else {
																						v421 = v427;
																						break 'b90;
																					}
																				}
																			} else {
																				v421 = v384;
																				break 'b90;
																			}
																		}
																		v422 = bic_r(v391, v330);
																		v423 = any(&v422);
																		if v423 {
																			v537 = i287fc33d2de4e71c(cx, fp.wrapping_add(89088), v422[0], v422[1], v373[0], v373[1], v373[2], v373[3]);
																			(v382, v383, v384) = (v422, v537, v421);
																			continue 'l69;
																		} else {
																			v387 = v421;
																			break 'b77;
																		}
																	} else {
																		v387 = v384;
																		break 'b77;
																	}
																} else {
																	v387 = v384;
																	break 'b77;
																}
															}
															if v332 {
																v541 = cgt_r(v387, splat(16u32 as u32));
																v542 = and_r(v331, v541);
																v543 = bsl_r(v542, splat(0u32 as u32), v329);
																v544 = orr_r(v330, v542);
																v545 = bic_r(v331, v544);
																v546 = any(&v545);
																if v546 {
																	v550 = add_r(v75, mul_r(splat(8u32 as u32), a5));
																	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v550, 1, v545, v269);
																	v554 = v267;
																	v555 = bic_r(v545, v554);
																	v557 = orr_r(v184, bsl_r(v555, splat(0u32 as u32), splat(8u32 as u32)));
																	v560 = orr_r(v557, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32((lo::<2, 4>(v151)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v562 = orr_r(v560, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v74.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v565 = bsl_r(v545, orr_r(v562, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), v543);
																	v95 = v565;
																	break 'b7;
																} else {
																	v95 = v543;
																	break 'b7;
																}
															} else {
																v95 = v329;
																break 'b7;
															}
														}
													} else {
														v95 = v329;
														break 'b7;
													}
												}
											} else {
												v95 = v284;
												break 'b7;
											}
										}
									} else {
										v95 = splat(0u32 as u32);
										break 'b7;
									}
								} else {
									v95 = splat(0u32 as u32);
									break 'b7;
								}
							} else {
								v95 = splat(0u32 as u32);
								break 'b7;
							}
						}
					} else {
						v95 = splat(0u32 as u32);
						break 'b7;
					}
				} else {
					v95 = splat(0u32 as u32);
					break 'b7;
				}
			}
		} else {
			v95 = splat(0u32 as u32);
			break 'b7;
		}
	}
	return v95;
}

/// `wv_xcount`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i7eb1e88614a13e7d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = i8a99115d6ea23b2c(cx, fp.wrapping_add(11264), v1[0], v1[1], a0, a1[0], a1[1], a2[0], a2[1]);
		v18 = cne_r(v17, splat(0u32 as u32));
		v21 = and_r(v18, splat(if ((a3 != 0u64)) { u32::MAX } else { 0 }));
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add_r(a2, splat(24u32 as u32));
			v28 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v22, v25), 1);
			{ let c0: R<2> = splat((1i64 as i32) as u32); i5f6287f5ee350f73(cx, fp.wrapping_add(11264), v22[0], v22[1], v14, a1[0], a1[1], a3, a4[0], a4[1], c0[0], c0[1], v28[0], v28[1], v17[0], v17[1]) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v32 = v18;
	v33 = bic_r(v1, v32);
	return bsl_r(v33, splat(0u32 as u32), splat(1u32 as u32));
}

/// `one_level`, called.
pub(super) unsafe extern "C" fn i7eccfbf8d6a11a91(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v66: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v103: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v96: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v134: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v161: R<2>;
	let mut v167: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v180: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v186: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v188: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v234: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v30 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v31 = v30.wrapping_sub(1u32);
	v33 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
	v36 = ldg_u32_o((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v3, v33), 1);
	v37 = add_r(a2, splat(1u32 as u32));
	v38 = if3a0f2f5a8609bd7(cx, fp.wrapping_add(36864), v3[0], v3[1], v19, v31);
	(v40, v41) = (v3, a2);
	'l1: loop {
		'b6: {
			v42 = any(&v40);
			if v42 {
				'b7: {
					v44 = cgt_r(v41, splat(0u32 as u32));
					v45 = v44;
					v46 = and_r(v40, v45);
					v47 = any(&v46);
					if v47 {
						v52 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), sub_r(v41, splat(1u32 as u32))));
						v55 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v46, v52), 1);
						v56 = { let c0: R<4> = splat64(v38 as u64); let c1: R<2> = splat(v31 as u32); i1275203aea46674c(cx, fp.wrapping_add(36864), v46[0], v46[1], a0, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v55[0], v55[1], v36[0], v36[1]) };
						v57 = bsl_r(v46, v56, v44);
						v60 = v57;
						break 'b7;
					} else {
						v60 = v44;
						break 'b7;
					}
				}
				v61 = v60;
				v62 = and_r(v40, v61);
				v63 = any(&v62);
				if v63 {
					v66 = bsl_r(v62, sub_r(v41, splat(1u32 as u32)), v41);
					(v40, v41) = (v62, v66);
					continue 'l1;
				} else {
					(v69, v70) = (v3, v37);
					break 'b6;
				}
			} else {
				(v69, v70) = (v3, v37);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v71 = any(&v69);
				if v71 {
					'b15: {
						v74 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v75 = clt_r(v70, splat(v74 as u32));
						v76 = v75;
						v77 = and_r(v69, v76);
						v78 = any(&v77);
						if v78 {
							v82 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), v70));
							v85 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v77, v82), 1);
							v86 = { let c0: R<4> = splat64(v38 as u64); let c1: R<2> = splat(v31 as u32); i1275203aea46674c(cx, fp.wrapping_add(36864), v77[0], v77[1], a0, c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v85[0], v85[1], v36[0], v36[1]) };
							v87 = bsl_r(v77, v86, v75);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v75;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v69, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v70, splat(1u32 as u32)), v70);
						(v69, v70) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v70);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v120 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v100));
							v123 = ld_u32(base_on(&v118, 0u64.wrapping_add((v20 as u64))), ix_on(v118, v120), 1);
							v126 = and_r(v116, ceq_r(v123, splat(1u32 as u32)));
							v127 = and_r(v112, v126);
							v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v101);
							v129 = orr_r(v102, v127);
							v130 = bic_r(v112, v129);
							v131 = any(&v130);
							if v131 {
								v134 = add_r(v100, splat(1u32 as u32));
								(v99, v100, v101, v102) = (v130, v134, v128, v129);
								continue 'l14;
							} else {
								(v105, v106) = (v129, v128);
								break 'b22;
							}
						} else {
							(v105, v106) = (v102, v101);
							break 'b22;
						}
					} else {
						(v105, v106) = (v102, v101);
						break 'b22;
					}
				}
				'b28: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						v137 = fla((fp as u64).wrapping_add(10496), 384);
						v138 = (fp as u64).wrapping_add(43776);
						v139 = (fp as u64).wrapping_add(99328);
						iba8aa90b6360e46e(cx, fp.wrapping_add(80896), v107[0], v107[1], a0, v26, v138.wrapping_sub(v139));
						v142 = fla((fp as u64).wrapping_add(44080), 384);
						stj_u32(v107, splat(v31 as u32), |j| (((fp as u64).wrapping_add(44080)).wrapping_add(j as u64 * 384)) as *mut u8);
						v144 = fla((fp as u64).wrapping_add(43952), 384);
						stj_u64(v107, splat64(v28 as u64), |j| (((fp as u64).wrapping_add(43952)).wrapping_add(j as u64 * 384)) as *mut u8);
						v146 = fla((fp as u64).wrapping_add(44072), 384);
						stj_u32(v107, v36, |j| (((fp as u64).wrapping_add(44072)).wrapping_add(j as u64 * 384)) as *mut u8);
						v148 = fla((fp as u64).wrapping_add(44056), 384);
						stj_u64(v107, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(44056)).wrapping_add(j as u64 * 384)) as *mut u8);
						v150 = fla((fp as u64).wrapping_add(44064), 384);
						stj_u64(v107, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(44064)).wrapping_add(j as u64 * 384)) as *mut u8);
						v152 = fla((fp as u64).wrapping_add(43776), 384);
						v153 = fla((fp as u64).wrapping_add(68608), 4);
						v155 = fla((fp as u64).wrapping_add(22784), 4);
						cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(43776), &v107, 384);
						v158 = i287fc33d2de4e71c(cx, fp.wrapping_add(36864), v107[0], v107[1], v137[0], v137[1], v137[2], v137[3]);
						(v163, v164, v165, v166) = (v107, v158, v105, v106);
						'l27: loop {
							'b33: {
								v167 = any(&v163);
								if v167 {
									v175 = cne_r(v164, splat(4294967295u32 as u32));
									v176 = and_r(v163, v175);
									v177 = any(&v176);
									if v177 {
										v180 = i267563597462cdb0(cx, fp.wrapping_add(36864), v176[0], v176[1], a0, v26, v164[0], v164[1], v31);
										(v183, v184, v185) = (v176, v41, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v186 = any(&v183);
												if v186 {
													v198 = clt_r(v184, v70);
													v201 = and_r(v198, ceq_r(v185, R([vdupq_n_u32(0); 2])));
													v202 = and_r(v183, v201);
													v203 = any(&v202);
													if v203 {
														'b44: {
															v206 = mul_r(splat(4u32 as u32), v184);
															v207 = add_r(splat(v24 as u32), v206);
															v210 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v202, v207), 1);
															v211 = cne_r(v210, splat(1u32 as u32));
															v212 = v211;
															v213 = and_r(v202, v212);
															v214 = any(&v213);
															if v214 {
																v217 = add_r(splat(v22 as u32), v206);
																v220 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v213, v217), 1);
																v221 = icb99b6822160a15a(cx, fp.wrapping_add(36864), v213[0], v213[1], a0, v220[0], v220[1], v31);
																v223 = bsl_r(v213, eq64(v221, v180), v211);
																v226 = v223;
																break 'b44;
															} else {
																v226 = v211;
																break 'b44;
															}
														}
														v227 = bsl_r(v202, v226, v185);
														v228 = bic_r(v202, v165);
														v229 = any(&v228);
														if v229 {
															v231 = add_r(v184, splat(1u32 as u32));
															(v183, v184, v185) = (v228, v231, v227);
															continue 'l34;
														} else {
															v188 = v227;
															break 'b39;
														}
													} else {
														v188 = v185;
														break 'b39;
													}
												} else {
													v188 = v185;
													break 'b39;
												}
											}
											v189 = bic_r(v176, v165);
											v191 = ceq_r(v188, R([vdupq_n_u32(0); 2]));
											v192 = and_r(v189, v191);
											v193 = bsl_r(v192, splat(if false { u32::MAX } else { 0 }), v166);
											v194 = orr_r(v165, v192);
											v195 = bic_r(v176, v194);
											v196 = any(&v195);
											if v196 {
												v234 = i287fc33d2de4e71c(cx, fp.wrapping_add(36864), v195[0], v195[1], v137[0], v137[1], v137[2], v137[3]);
												(v163, v164, v165, v166) = (v195, v234, v194, v193);
												continue 'l27;
											} else {
												(v169, v170) = (v194, v193);
												break 'b33;
											}
										}
									} else {
										(v169, v170) = (v165, v166);
										break 'b33;
									}
								} else {
									(v169, v170) = (v165, v166);
									break 'b33;
								}
							}
							v171 = bic_r(v107, v169);
							v172 = bsl_r(v171, splat(if true { u32::MAX } else { 0 }), v170);
							v161 = v172;
							break 'b28;
						}
					} else {
						v161 = v106;
						break 'b28;
					}
				}
				return v161;
			}
		}
	}
}

/// `rl_cell`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i7f04a39d10ff478d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v88: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v89: u64;
	let mut v55: R<4>;
	let mut v90: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i72956fcfd1d38e18(cx, fp.wrapping_add(9216), v1[0], v1[1], a1, a2[0], a2[1], a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i7d5e4b3407c393b9(cx, fp.wrapping_add(9216), v23[0], v23[1], a0, a3[0], a3[1], a4, v20[0], v20[1]);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 4);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v88 = v41.wrapping_shl(5u64 as u32);
						v42 = add64(v39, splat64(v88 as u64));
						v44 = id34190574903a908(cx, fp.wrapping_add(9216), v31[0], v31[1], a0, a3[0], a3[1], a4, 11u32.wrapping_add(v38));
						{ let v: R<4> = v44; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v31, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v31, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 4);
			v89 = (fp as u64).wrapping_add(7168);
			v55 = fla((fp as u64).wrapping_add(8192), 4);
			v90 = (fp as u64).wrapping_add(8192);
			v56 = { let c0: R<4> = splat64(a0 as u64); ie1447eafebe94c1f(cx, fp.wrapping_add(9216), v31[0], v31[1], c0[0], c0[1], c0[2], c0[3], v53[0], v53[1], v89, v90) };
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v76 = if29bf7ac1a461212(cx, fp.wrapping_add(9216), v62[0], v62[1], a0, v75[0], v75[1]);
				v77 = fla((fp as u64).wrapping_add(8320), 4);
				v78 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `wave_gate_pick_items_inner`, called.
pub(super) unsafe extern "C" fn i7f0660b2b366b366(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = icc668b942b358a25(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `layer_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i7f0cf9937f6a94bc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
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
			v32 = ib13bef0b2f55cb50(cx, fp.wrapping_add(3584), v2[0], v2[1], v18, a1.wrapping_sub(v20), a2[0], a2[1]);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ifff4a7dfb178a450(cx, fp.wrapping_add(5120), v2[0], v2[1], v18, 0u32, a1, a2[0], a2[1], 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = iaf58395bae5c518e(cx, fp.wrapping_add(3584), v2[0], v2[1], v22, a1.wrapping_sub(v20), a2[0], a2[1]);
					v36 = v44;
					break 'b6;
				} else {
					v47 = iad68358d7093e975(cx, fp.wrapping_add(3584), v2[0], v2[1], v22, a1.wrapping_sub(v20), a2[0], a2[1]);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `sk_label_add`, called.
pub(super) unsafe extern "C" fn i7f1246e62f0ff73a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v6: R<2>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v101: R<2>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i551504f899cecefe(cx, fp.wrapping_add(2048), v26[0], v26[1], a0, a1[0], a1[1], a1[2], a1[3]);
					v42 = ldg_u64_o((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					idc9c8c7917124dfa(cx, fp.wrapping_add(2048), v50[0], v50[1], a0);
					v54 = i551504f899cecefe(cx, fp.wrapping_add(2048), v50[0], v50[1], a0, a1[0], a1[1], a1[2], a1[3]);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words2(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words2(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words2(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `ukl_tg_exclusive_sum`, called.
pub(super) unsafe extern "C" fn i7f14204c8602f79f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64, a4: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v110: u32;
	let mut v85: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v94: R<4>;
	let mut v98: u32;
	let mut v101: u32;
	let mut v102: u32;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: u32;
	let mut v121: u32;
	v1 = k;
	v11 = and_r(a1, splat(7));
	v12 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v13 = a2.checked_div(8u32).unwrap_or(0);
	if ((v13 <= 1u32)) {
		v16 = fla((fp as u64).wrapping_add(2048), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v18 = ie65601395cdb24ad(cx, fp.wrapping_add(6144), v1[0], v1[1], a0[0], a0[1], v11[0], v11[1]);
		v19 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v18.0[1]); vst1q_u32(_ka.as_mut_ptr(), v1.0[1]); splat(if _ka[3] != 0 { _a[3] } else { 0 }) };
		{ let v = v19; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v21 = fla((fp as u64).wrapping_add(1792), 8);
		stj_u32(v1, sub_r(v18, a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
		v24 = fla((fp as u64).wrapping_add(1796), 8);
		v25 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		stj_u32(v1, v25, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
		v27 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v31 = fla((fp as u64).wrapping_add(2048), 4);
			v32 = ie65601395cdb24ad(cx, fp.wrapping_add(4608), v1[0], v1[1], a0[0], a0[1], v11[0], v11[1]);
			{ let v = v32; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v35 = ceq_r(v11, splat(7u32 as u32));
			v36 = and_r(v1, v35);
			v37 = any(&v36);
			if v37 {
				v41 = add64(splat64(a3 as u64), mul64(cat_w(v12, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let i = words2(v12); stj_u32(v36, v42, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v13 <= 8u32)) {
				v50 = clt_r(v11, splat(v13 as u32));
				v51 = and_r(v1, v50);
				v52 = bic_r(v1, v50);
				v56 = ldg_u32_o(base_on(&v51, 0u64.wrapping_add((a3 as u64))), ix_on(v51, v11), 4);
				v57 = bsl_r(v52, splat(0u32 as u32), v56);
				v58 = ie65601395cdb24ad(cx, fp.wrapping_add(4608), v1[0], v1[1], v57[0], v57[1], v11[0], v11[1]);
				v59 = fla((fp as u64).wrapping_add(1792), 8);
				v60 = sub_r(v58, v57);
				v62 = { let v = words2(v60); let l = words2(and_r(v12, splat(7u32 as u32))); let b = bits(&v1); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
				v63 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				stj_u32(v1, sub_r(add_r(v62, v63), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v67 = fla((fp as u64).wrapping_add(1796), 8);
				v68 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v58.0[1]); vst1q_u32(_ka.as_mut_ptr(), v1.0[1]); splat(if _ka[3] != 0 { _a[3] } else { 0 }) };
				stj_u32(v1, v68, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				'b13: {
					v72 = ceq_r(a1, splat(0u32 as u32));
					v73 = and_r(v1, v72);
					v74 = any(&v73);
					if v74 {
						'b16: {
							if v74 {
								if ((0u32 < v13)) {
									(v101, v102) = (0u32, 0u32);
									'l17: loop {
										v105 = a3.wrapping_add((((v101 as u64)).wrapping_mul(4u64)));
										v106 = (((v105 as u64)) as *const u32).read_unaligned();
										(((v105 as u64)) as *mut u32).write_unaligned(v102);
										v108 = v102.wrapping_add(v106);
										if v74 {
											v121 = v101.wrapping_add(1u32);
											if v74 {
												if ((v121 < v13)) {
													(v101, v102) = (v121, v108);
													continue 'l17;
												} else {
													v110 = v108;
													break 'b16;
												}
											} else {
												v110 = v108;
												break 'b16;
											}
										} else {
											v110 = v108;
											break 'b16;
										}
									}
								} else {
									v110 = 0u32;
									break 'b16;
								}
							} else {
								v110 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v110);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v85 = fla((fp as u64).wrapping_add(1792), 8);
				v89 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v12), 4);
				v90 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				stj_u32(v1, sub_r(add_r(v89, v90), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v94 = fla((fp as u64).wrapping_add(1796), 8);
				v98 = (((a3.wrapping_add((((v13 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				stj_u32(v1, splat(v98 as u32), |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			}
		}
		v77 = fla((fp as u64).wrapping_add(1792), 8);
		v78 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `consolidate_place`'s chunk of every lane.
pub(super) unsafe fn i7f5f4f7e91421f38(cx: Cx) {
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
	i51c9f01ed85ac9bc(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

