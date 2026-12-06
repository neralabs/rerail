//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12a3c64b2c4da780(cx: Cx) {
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
	i727c5ae88a09a2c7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i12f2780d7ca723cd(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v11: R<2>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u64;
	let mut v182: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	v11 = k;
	v54 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(7936);
	v62 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(27136), v11);
	v64 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = ia215259217eebe44(cx, fp.wrapping_add(27136), v11, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v71 = i6506bd37c82c5674(cx, fp.wrapping_add(27136), v11, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v88 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v89 = (v88 != 0u32);
			if v89 {
				v96 = v89;
				break 'b5;
			} else {
				v93 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v94 = (v93 != 0u32);
				v96 = v94;
				break 'b5;
			}
		}
		if v96 {
			return ;
		} else {
			v101 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v106 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v101, splat(v106 as u32));
			v109 = and_r(v11, v108);
			v110 = bic_r(v11, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v115 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v110, v61, v114);
				v117 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v118 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v110, v61, v117);
				v120 = (((v118.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v124 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v120 as u32), v101), splat(3u32 as u32))));
				v127 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v110, v124), 1);
				v128 = (((v78 as u64)) as *const u32).read_unaligned();
				v131 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v127.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v132 = and_r(v110, v131);
				v133 = orr_r(v109, v132);
				v134 = bic_r(v110, v133);
				v135 = any(&v134);
				if v135 {
					v138 = v75.wrapping_add(20u64);
					v139 = (((v138 as u64)) as *const u32).read_unaligned();
					v140 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v134, v61, v139);
					v141 = ia98caf6a8a00cea0(cx, fp.wrapping_add(27136), v134, v115, v140, v118, v101, v128, 3u32);
					v143 = ceq_r(v141, splat(4294967295u32 as u32));
					v144 = and_r(v134, v143);
					v145 = orr_r(v133, v144);
					v146 = bic_r(v134, v145);
					v147 = any(&v146);
					if v147 {
						'b16: {
							v150 = (fp as u64).wrapping_add(21248);
							v151 = v75.wrapping_add(24u64);
							v152 = (((v151 as u64)) as *const u32).read_unaligned();
							v153 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v152);
							v155 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v156 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v155);
							v158 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v160 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v162 = (((v75.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v163 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v162);
							v164 = (fp as u64).wrapping_add(23040);
							i2eaf1d84988a9335(cx, fp.wrapping_add(27136), v146, v75, v153, v156, 8u32, v158, v160, v163);
							v166 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v166 as u64) as *const u8, (v164 as u64) as *mut u8, 56);
							core::ptr::copy((v164 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
							v169 = iccbc8b7316dbdae0(cx, fp.wrapping_add(27136), v146, v115, v118, v101, v128);
							v170 = v169;
							v171 = and_r(v146, v170);
							v172 = bic_r(v146, v170);
							v173 = any(&v171);
							if v173 {
								v177 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v178 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v171, v61, v177);
								v181 = v178;
								break 'b16;
							} else {
								v181 = v54;
								break 'b16;
							}
						}
						'b19: {
							v182 = any(&v172);
							if v182 {
								v185 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v186 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v172, v61, v185);
								v187 = bsl_w(v172, splat64(v186 as u64), splat64(v181 as u64));
								v190 = v187;
								break 'b19;
							} else {
								v190 = splat64(v181 as u64);
								break 'b19;
							}
						}
						v191 = and_r(v127, splat(268435455u32 as u32));
						v192 = v75.wrapping_add(8u64);
						v193 = (((v192 as u64)) as *const u32).read_unaligned();
						v194 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v193);
						v195 = v75.wrapping_add(12u64);
						v196 = (((v195 as u64)) as *const u32).read_unaligned();
						v197 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v196);
						v198 = (((v138 as u64)) as *const u32).read_unaligned();
						v199 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v198);
						v200 = (((v151 as u64)) as *const u32).read_unaligned();
						v201 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v200);
						v202 = if44a342df0f7ce6f(cx, fp.wrapping_add(27136), v146, v61, v115, v194, v197, v199, v201, v150, v118, v101, v141, 3u32);
						v203 = (((v192 as u64)) as *const u32).read_unaligned();
						v204 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v203);
						v205 = (((v195 as u64)) as *const u32).read_unaligned();
						v206 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v205);
						v207 = (((v138 as u64)) as *const u32).read_unaligned();
						v208 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v207);
						v209 = (((v151 as u64)) as *const u32).read_unaligned();
						v210 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v146, v61, v209);
						v211 = i96e015e4c05fcc40(cx, fp.wrapping_add(27136), v146, splat64(v61 as u64), splat64(v115 as u64), splat64(v204 as u64), splat64(v206 as u64), splat64(v208 as u64), splat64(v210 as u64), splat64(v150 as u64), splat64(v118 as u64), v101, v141, 3u32, v190, v191);
						v212 = add_r(v191, v211);
						(v214, v215) = (v146, v212);
						'l20: loop {
							v216 = any(&v214);
							if v216 {
								v220 = clt_r(v215, add_r(v191, v202));
								v221 = and_r(v214, v220);
								v222 = any(&v221);
								if v222 {
									i68dc64dc3719c9e8(cx, fp.wrapping_add(27136), v221, v190, v215);
									v226 = bic_r(v221, v145);
									v227 = any(&v226);
									if v227 {
										v230 = add_r(v215, splat(1u32 as u32));
										(v214, v215) = (v226, v230);
										continue 'l20;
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
			} else {
				return ;
			}
		}
	}
}

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i132e64be3254b9d7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v2: R<2>;
	let mut v29: u64;
	let mut v31: R<4>;
	let mut v32: R<4>;
	v2 = k;
	v29 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	v31 = fla((fp as u64).wrapping_add(17920), 368);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 368), [(v29.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `ch_reads_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i133bc1caa99b5e63(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	'b3: {
		v2 = k;
		v8 = lda_u32(add64(a0, splat64(436u64 as u64)), v2);
		v10 = eq64(a1, cat_w(v8, R([vdupq_n_u32(0); 2])));
		v11 = v10;
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32(add64(a0, splat64(440u64 as u64)), v12);
			v19 = bsl_r(v12, eq64(a1, cat_w(v16, R([vdupq_n_u32(0); 2]))), v10);
			v22 = v19;
			break 'b3;
		} else {
			v22 = v10;
			break 'b3;
		}
	}
	'b6: {
		v23 = v22;
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			v27 = if2ead21e5d5cfced(cx, fp.wrapping_add(1536), v24, a0, a1, a2);
			v29 = bsl_r(v24, cne_r(v27, splat(0u32 as u32)), v22);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v22;
			break 'b6;
		}
	}
	return v32;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i137aa4ee84cb34cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = if4d177b29973b08b(cx, fp.wrapping_add(9216), v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = if4d177b29973b08b(cx, fp.wrapping_add(15872), v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = if4d177b29973b08b(cx, fp.wrapping_add(9216), v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `fx_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i138aa4c30255d865(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `ch_negates_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i139f53d07ee1c1c1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: bool;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v64: R<2>;
	let mut v86: u32;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v79: bool;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v69: R<2>;
	let mut v98: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v22 = a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49) = (v39, v8, 0u32, v18);
			'l3: loop {
				'b12: {
					'b9: {
						v53 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v57 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v57.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v57 & 255u32)) == 255u32)) {
								'b13: {
									if ((v53 == v32)) {
										break 'b13;
									} else {
										v79 = iead967f395f65526(cx, fp.wrapping_add(3584), v3, a0, a1, a2, v53, v32);
										if v79 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v69 = orr_r(v47, v3);
								(v92, v93, v94) = (v69, v46, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v86 = (((a0.wrapping_add(((v46.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v90 = v46.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v86))));
					(v92, v93, v94) = (v47, v90, v49);
					break 'b12;
				}
				v95 = bic_r(v3, v92);
				v96 = any(&v95);
				if v96 {
					v98 = v48.wrapping_add(1u32);
					if v96 {
						if ((v98 < v43)) {
							(v46, v47, v48, v49) = (v93, v92, v98, v94);
							continue 'l3;
						} else {
							(v62, v63) = (v92, v94);
							break 'b4;
						}
					} else {
						(v62, v63) = (v92, v94);
						break 'b4;
					}
				} else {
					(v62, v63) = (v92, v94);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v8, v18);
			break 'b4;
		}
	}
	v64 = bic_r(v3, v62);
	return (if any(&v64) { false } else { v63 });
}

/// `clif_rel_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13b77bae45dcdda5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	let mut v34: R<4>;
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
	let mut v99: R<4>;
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
					v99 = i7effba9ace8a84b9(cx, fp.wrapping_add(8704), v3, a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i7effba9ace8a84b9(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13e2a8d79e41fc76(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(38912), v5);
	v54 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = fla((fp as u64).wrapping_add(26880), 216);
				ie0f31f32b53b999f(cx, fp.wrapping_add(38912), v100, v51, v65, v68, true);
				v106 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v100, 216);
				v110 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v100, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				i21153c6e1143428c(cx, fp.wrapping_add(38912), v100, v113, v110);
				v116 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v100, 64);
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v123 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v100, v51, v124);
				v126 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v100) as u64 * 64)) as *const u32).read_unaligned();
				if864b50b9596bd4e(cx, fp.wrapping_add(38912), v100, v103, v119, 12u32, v119, v126, v123, v110, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i13f769e890b621d1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = i126eab6a1d4766a3(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
			v12 = cne_r(v11, splat(4294967295u32 as u32));
			v13 = v12;
			v14 = and_r(v0, v13);
			v15 = any(&v14);
			if v15 {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 80);
					v22 = (l64(a0)[first(&v14) & 7] as u64);
					v24 = eq64(a0, splat64(v22 as u64));
					v25 = bic_r(v14, v24);
					v26 = any(&v25);
					if v26 {
						i076be9ed149cb9ff(cx, fp.wrapping_add(9728), v14, a0, v11);
						v30 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					} else {
						ib456cca0e4dcbdbf(cx, fp.wrapping_add(9728), v14, v22, v11);
						v34 = fla((fp as u64).wrapping_add(18432), 80);
						cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v14, 80);
						break 'b8;
					}
				}
				v37 = ib89ec2f80d7a298e(cx, fp.wrapping_add(9728), v14, a0, a1, v11, v21, a2);
				v38 = bsl_r(v14, v37, v12);
				v19 = v38;
				break 'b5;
			} else {
				v19 = v12;
				break 'b5;
			}
		} else {
			v17 = i049f6971c385e090(cx, fp.wrapping_add(0), v0, v5, a1, a2);
			v19 = v17;
			break 'b5;
		}
	}
	return v19;
}

/// `intern_made_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14412c1a4c1ccf9d(cx: Cx) {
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
	id8e6d5597c3ade3e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1486210fcfd32400(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = i6095ad22454fe153(cx, fp.wrapping_add(3072), v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = i9c5f41e028bc8e44(cx, fp.wrapping_add(3072), v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, v15);
			'l3: loop {
				v22 = idf4bcfb4962d0926(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = v19.wrapping_add(v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = v15;
			break 'b4;
		}
	}
	return v26;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14bc65973b82b3c7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
						v33 = iaa5081ff43ef57fb(cx, fp.wrapping_add(2048), v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i0dbd514d420220c9(cx, fp.wrapping_add(0), v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `wv_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14c24884afb1c463(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v13 = (l64(a0)[first(&v0) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = ceq_r(a1, splat(2u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					v28 = icac669ec0f54e8e1(cx, fp.wrapping_add(1536), v21, a0, a2, a3);
					(v31, v32) = (v21, v28);
					break 'b6;
				} else {
					(v31, v32) = (v5, splat(v7 as u32));
					break 'b6;
				}
			}
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b11: {
					v37 = ceq_r(a1, splat(3u32 as u32));
					v38 = and_r(v33, v37);
					v39 = any(&v38);
					if v39 {
						v42 = add_r(a3, splat(1u32 as u32));
						v45 = lda_u32_o(add64(add64(a0, splat64(40u64 as u64)), splat64(4u64 as u64)), v38);
						v47 = clt_r(v42, v45);
						v48 = bic_r(v38, v47);
						v50 = bsl_r(v38, bsl_r(v48, splat(4294967295u32 as u32), v42), v32);
						v51 = orr_r(v31, v38);
						(v54, v55) = (v51, v50);
						break 'b11;
					} else {
						(v54, v55) = (v31, v32);
						break 'b11;
					}
				}
				v56 = bic_r(v33, v54);
				v57 = bsl_r(v56, splat(4294967295u32 as u32), v55);
				v26 = v57;
				break 'b5;
			} else {
				v26 = v32;
				break 'b5;
			}
		} else {
			v24 = i7e43646021a402d8(cx, fp.wrapping_add(0), v0, v13, a1, a2, a3);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wv_rhead`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14d16cbe77a6780b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i5c52cb3b79db051f(cx, fp.wrapping_add(10752), v40, v17, a1, a2, a3);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i14fd63d73ee3af96(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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

/// `phase_stats`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1521e779619caff0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: i64;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v103: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((fp as u64).wrapping_add(3584), 288);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v1, 288);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v37); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words2(v29); let w1 = words2(v39); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = ic6d553f23443df54(cx, fp.wrapping_add(16896), v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32_o(add64(v25, v35), v44);
				v84 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = i2cae0c20ed2aafbc(cx, fp.wrapping_add(16896), v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = iffad2e5754f1608d(cx, fp.wrapping_add(18432), v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v157 = add_r(v100, splat(a5 as u32));
							(v99, v100, v101, v102) = (v121, v157, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = i8c8f6ef276f071fc(cx, fp.wrapping_add(16896), v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = i8c8f6ef276f071fc(cx, fp.wrapping_add(16896), v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v160 = lda_u64(a1, v116);
				v161 = add64(a1, splat64(16u64 as u64));
				v162 = lda_u32(v161, v116);
				v163 = 16u32.wrapping_mul(a3);
				sta_u64_o(add64(v160, cat_w(add_r(v162, splat(v163 as u32)), R([vdupq_n_u32(0); 2]))), v116, v109);
				v168 = lda_u64(a1, v116);
				v169 = lda_u32(v161, v116);
				sta_u64_o(add64(v168, cat_w(add_r(add_r(v169, splat(v163 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rr_text`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15277b1181c8da03(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v8: u64;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	v1 = k;
	v6 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v8 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v10 = fla((fp as u64).wrapping_add(520), 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i15eb3dbc8a734aea(cx, fp.wrapping_add(2560), v1, v12, v13, v14, a1);
	stj_u32(v1, v15, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(524), 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = icdb937812ca7e47e(cx, fp.wrapping_add(2560), v1, v18, v13, v19, a1);
	stj_u32(v1, v20, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v24 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `merge_place_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15a11a1de5a8f3ef(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(39936), v6);
	v54 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ia215259217eebe44(cx, fp.wrapping_add(39936), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i6506bd37c82c5674(cx, fp.wrapping_add(39936), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((fp as u64).wrapping_add(20992), 216);
			v121 = fla((fp as u64).wrapping_add(27904), 216);
			ie0f31f32b53b999f(cx, fp.wrapping_add(39936), v6, v51, v65, v68, false);
			v123 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v6, v51, v130);
			v132 = fla((fp as u64).wrapping_add(36864), 64);
			i21153c6e1143428c(cx, fp.wrapping_add(39936), v6, v131, v127);
			v134 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = if4d177b29973b08b(cx, fp.wrapping_add(39936), v6, v51, v137);
			id14339bced87d6e4(cx, fp.wrapping_add(39936), v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `sk_labels_begin`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15a2b60fb5b96d1d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v5: R<2>;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: u64;
	let mut v31: bool;
	let mut v44: u32;
	let mut v33: u64;
	let mut v34: u64;
	v5 = k;
	(((a0.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(128u64);
	v22 = 0u32;
	'l1: loop {
		'b6: {
			v23 = a0.wrapping_add(18768u64);
			v26 = v23.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
			(((v26.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
			(((v26.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v31 = any(&v5);
			if v31 {
				v44 = v22.wrapping_add(1u32);
				if v31 {
					if ((v44 < 128u32)) {
						v22 = v44;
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
		v33 = a0.wrapping_add(56u64);
		v34 = a0.wrapping_add(64u64);
		(((a0.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v34 as u64)) as *mut u64).write_unaligned(0u64);
		(((v33 as u64)) as *mut u64).write_unaligned(0u64);
		(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(2u64);
		(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
		return ;
	}
}

/// `wv_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15af50fa3127a620(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v58: u32;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v27 = lda_u32_o(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, 0u32, v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(splat(v35 as u32), a2);
					v42 = and_r(v39, clt_r(splat(v35 as u32), v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v58 = v35.wrapping_add(1u32);
							(v34, v35, v36) = (v43, v58, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = ic0353306f49f35dc(cx, fp.wrapping_add(0), v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15cd18e2f38668d2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `clif_tape_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15eb3dbc8a734aea(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ibb713840efbdcce7(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i6158645f6eacd94b(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i15fbdcbcec1d78e1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = i82b155760a7a5560(cx, fp.wrapping_add(2560), v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v18, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v18, v35, v19);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v38, v40);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i16055c6a365784f0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v38: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v87: R<4>;
	let mut v91: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v151: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v174: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v199: bool;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v201: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v202: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v307: bool;
	let mut v246: R<2>;
	let mut v254: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<4>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v345: R<2>;
	let mut v358: bool;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v406: R<4>;
	let mut v408: R<4>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<4>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: u32;
	let mut v420: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v381: bool;
	let mut v421: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v423: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v433: R<4>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: u32;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: bool;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v451: R<2>;
	let mut v514: R<4>;
	let mut v518: R<4>;
	let mut v520: R<4>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v527: R<2>;
	let mut v466: R<4>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v473: R<4>;
	let mut v475: u64;
	let mut v480: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v537: R<4>;
	let mut v538: R<4>;
	let mut v539: R<4>;
	let mut v540: u64;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v562: R<2>;
	let mut v563: u32;
	let mut v564: R<2>;
	let mut v483: u32;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v548: R<4>;
	let mut v552: R<4>;
	let mut v565: bool;
	let mut v556: R<4>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v575: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v567: R<2>;
	let mut v495: u32;
	let mut v583: R<4>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v597: u32;
	let mut v598: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v573: R<2>;
	let mut v599: bool;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: bool;
	let mut v601: R<2>;
	let mut v616: R<4>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v623: R<4>;
	let mut v625: u64;
	let mut v630: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v633: u32;
	let mut v640: R<2>;
	let mut v641: u32;
	let mut v642: R<4>;
	let mut v638: R<2>;
	let mut v643: bool;
	let mut v650: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: bool;
	let mut v645: R<4>;
	let mut v666: u32;
	let mut v657: R<4>;
	let mut v659: R<4>;
	let mut v660: R<4>;
	let mut v646: R<4>;
	let mut v648: R<2>;
	let mut v663: u32;
	'b4: {
		v11 = k;
		v32 = 0u32;
		v33 = 0u64;
		v38 = false;
		v43 = 0u64;
		v44 = (l64(a0)[first(&v11) & 7] as u64);
		v46 = eq64(a0, splat64(v44 as u64));
		v47 = bic_r(v11, v46);
		v48 = any(&v47);
		if v48 {
			v51 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
			(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v11, v51, splat64(v43 as u64), splat64(v43 as u64), splat64(v43 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v69 = any(&v57);
				if v69 {
					v72 = cne_r(v58, splat(4294967295u32 as u32));
					v73 = and_r(v57, v72);
					v74 = any(&v73);
					if v74 {
						'b11: {
							v77 = fla((fp as u64).wrapping_add(768), 80);
							v78 = fla((fp as u64).wrapping_add(3328), 80);
							v79 = (l64(a0)[first(&v73) & 7] as u64);
							v81 = eq64(a0, splat64(v79 as u64));
							v82 = bic_r(v73, v81);
							v83 = any(&v82);
							if v83 {
								i076be9ed149cb9ff(cx, fp.wrapping_add(9728), v73, a0, v58);
								v87 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v73, 80);
								break 'b11;
							} else {
								ib456cca0e4dcbdbf(cx, fp.wrapping_add(9728), v73, v79, v58);
								v91 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v73, 80);
								break 'b11;
							}
						}
						cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3328), &v73, 80);
						v96 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v98 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v100 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v106 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v108 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v110 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v112 = cne_r(ld_u8(((fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v113 = bsl_w(v73, v96, v59);
						v114 = bsl_w(v73, v98, v60);
						v115 = bsl_w(v73, v100, v61);
						v116 = bsl_r(v73, v102, v62);
						v117 = bsl_r(v73, v104, v63);
						v118 = bsl_r(v73, v106, v64);
						v119 = bsl_r(v73, v108, v65);
						v120 = bsl_r(v73, v110, v66);
						v121 = bsl_r(v73, v112, v67);
						v122 = sub_r(v118, v117);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(768), iota(0), 80), &v73, 80);
						v126 = ceq_r(v122, splat(0u32 as u32));
						v127 = and_r(v73, v126);
						v128 = bic_r(v73, v127);
						v129 = any(&v128);
						if v129 {
							'b18: {
								v131 = v121;
								v132 = and_r(v128, v131);
								v133 = any(&v132);
								if v133 {
									'b19: {
										v136 = add64(a0, splat64(304u64 as u64));
										v137 = lda_u32(v136, v132);
										v139 = cne_r(v137, splat(0u32 as u32));
										v140 = and_r(v132, v139);
										v141 = bic_r(v132, v139);
										v142 = any(&v140);
										if v142 {
											v151 = lda_u64(add64(a0, splat64(280u64 as u64)), v140);
											v159 = lda_u64(add64(v113, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v151, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v140);
											v162 = v159;
											break 'b19;
										} else {
											v162 = splat64(v33 as u64);
											break 'b19;
										}
									}
									v163 = bsl_w(v141, splat64(0u64 as u64), v162);
									v165 = eq64(v163, splat64(0u64 as u64));
									v166 = and_r(v132, v165);
									v168 = bsl_r(v166, add_r(v68, v122), v68);
									v169 = orr_r(v127, v166);
									v170 = bic_r(v132, v169);
									v171 = any(&v170);
									if v171 {
										v174 = lda_u32(add64(v113, splat64(632u64 as u64)), v170);
										v181 = mul64(shr64(add64(add64(v163, mul64(splat64(4u64 as u64), add64(cat_w(v174, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v182 = i3275367ae6c266f9(cx, fp.wrapping_add(9728), v170, a0, 0u32);
										v193 = lda_u32(add64(v113, add64(v163, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v182, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v174)), R([vdupq_n_u32(0); 2])))), v170);
										(v196, v197, v198) = (v170, v193, v168);
										'l26: loop {
											'b34: {
												v199 = any(&v196);
												if v199 {
													v205 = cne_r(v197, splat(0u32 as u32));
													v206 = and_r(v196, v205);
													v207 = any(&v206);
													if v207 {
														'b43: {
															v211 = sub_r(add_r(v117, v197), splat(1u32 as u32));
															v212 = lda_u32(v136, v206);
															v213 = ibae4f2dfbf03480e(cx, fp.wrapping_add(9728), v206, a0, v77, v211, v212);
															v214 = ceq_r(v213, splat((0i64 as i32) as u32));
															v215 = v214;
															v216 = and_r(v206, v215);
															v217 = any(&v216);
															if v217 {
																'b45: {
																	v220 = fla((fp as u64).wrapping_add(9984), 80);
																	cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(768), &v216, 80);
																	v222 = add64(a0, splat64(352u64 as u64));
																	v223 = lda_u32(v222, v216);
																	v224 = cne_r(v223, splat(4294967295u32 as u32));
																	v225 = v224;
																	v226 = and_r(v216, v225);
																	v227 = any(&v226);
																	if v227 {
																		v236 = lda_u32(v222, v226);
																		v237 = i74bd6b5b7d04d110(cx, fp.wrapping_add(13312), v226, v220, v211, v236);
																		v239 = lda_u64(add64(a0, splat64(360u64 as u64)), v226);
																		v241 = bsl_r(v226, ge64s(v237, v239), v224);
																		v244 = v241;
																		break 'b45;
																	} else {
																		v244 = v224;
																		break 'b45;
																	}
																}
																v246 = bsl_r(v216, ceq_r(v244, R([vdupq_n_u32(0); 2])), v214);
																v230 = v246;
																break 'b43;
															} else {
																v230 = v214;
																break 'b43;
															}
														}
														v231 = v230;
														v232 = and_r(v206, v231);
														v234 = bsl_r(v232, add_r(v198, splat(1u32 as u32)), v198);
														if v207 {
															v254 = lda_u32(add64(v113, add64(v181, cat_w(mul_r(splat(4u32 as u32), sub_r(v197, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v206);
															(v196, v197, v198) = (v206, v254, v234);
															continue 'l26;
														} else {
															v201 = v234;
															break 'b34;
														}
													} else {
														v201 = v198;
														break 'b34;
													}
												} else {
													v201 = v198;
													break 'b34;
												}
											}
											v202 = orr_r(v169, v170);
											(v145, v146) = (v202, v201);
											break 'b18;
										}
									} else {
										(v145, v146) = (v169, v168);
										break 'b18;
									}
								} else {
									(v145, v146) = (v127, v68);
									break 'b18;
								}
							}
							v147 = bic_r(v128, v145);
							v148 = any(&v147);
							if v148 {
								'b27: {
									v257 = add64(a0, splat64(304u64 as u64));
									v258 = lda_u32(v257, v147);
									v259 = cne_r(v258, splat(0u32 as u32));
									v260 = v259;
									v261 = and_r(v147, v260);
									v262 = any(&v261);
									if v262 {
										v265 = i42bba078202114b4(cx, fp.wrapping_add(9728), v261, a0, v58);
										v267 = bsl_r(v261, ceq_r(v265, R([vdupq_n_u32(0); 2])), v259);
										v270 = v267;
										break 'b27;
									} else {
										v270 = v259;
										break 'b27;
									}
								}
								v271 = v270;
								v272 = and_r(v147, v271);
								v273 = orr_r(v145, v272);
								v274 = bic_r(v147, v273);
								v275 = any(&v274);
								if v275 {
									v277 = i28d3464ca93f06ae(cx, fp.wrapping_add(9728), v274, a0, v77);
									v278 = v277;
									v279 = and_r(v274, v278);
									v280 = add64(a0, splat64(332u64 as u64));
									v281 = lda_u32(v280, v279);
									v282 = add64(a0, splat64(328u64 as u64));
									v283 = lda_u32(v282, v279);
									v286 = bsl_r(v279, add_r(v146, sub_r(v281, v283)), v146);
									v287 = orr_r(v273, v279);
									v288 = bic_r(v274, v287);
									v289 = any(&v288);
									if v289 {
										v292 = lda_u32(v257, v288);
										v294 = ceq_r(v292, splat(0u32 as u32));
										v295 = and_r(v288, v294);
										v297 = bsl_r(v295, add_r(v286, v122), v286);
										v298 = orr_r(v287, v295);
										v299 = bic_r(v288, v298);
										v300 = any(&v299);
										if v300 {
											(v305, v306) = (v299, splat(0u32 as u32));
											'l44: loop {
												'b52: {
													v307 = any(&v305);
													if v307 {
														'b53: {
															v315 = lda_u32(v257, v305);
															v316 = clt_r(v306, v315);
															v318 = and_r(v316, clt_r(v306, v120));
															v319 = v318;
															v320 = and_r(v305, v319);
															v321 = any(&v320);
															if v321 {
																v326 = lda_u8(add64(v114, cat_w(v306, R([vdupq_n_u32(0); 2]))), v320);
																v327 = v326;
																v329 = lda_u64(add64(a0, splat64(280u64 as u64)), v320);
																v336 = bsl_r(v320, ceq_r(v327, and_r((lo::<2, 4>(shrv64(v329, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v306), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v318);
																v339 = v336;
																break 'b53;
															} else {
																v339 = v318;
																break 'b53;
															}
														}
														v340 = v339;
														v341 = and_r(v305, v340);
														v342 = any(&v341);
														if v342 {
															v345 = bsl_r(v341, add_r(v306, splat(1u32 as u32)), v306);
															(v305, v306) = (v341, v345);
															continue 'l44;
														} else {
															break 'b52;
														}
													} else {
														break 'b52;
													}
												}
												'b59: {
													v309 = lda_u32(v257, v299);
													v311 = ceq_r(v306, v309);
													v312 = and_r(v299, v311);
													v313 = any(&v312);
													if v313 {
														(v355, v356, v357) = (v312, v117, v118);
														'l58: loop {
															'b66: {
																v358 = any(&v355);
																if v358 {
																	v361 = clt_r(v356, v357);
																	v362 = and_r(v355, v361);
																	v363 = any(&v362);
																	if v363 {
																		v367 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v356, v357).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																		v368 = ibae4f2dfbf03480e(cx, fp.wrapping_add(9728), v362, a0, v77, v367, v306);
																		v370 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v368.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																		v371 = and_r(v362, v370);
																		v372 = bic_r(v362, v370);
																		v374 = bsl_r(v371, add_r(v367, splat(1u32 as u32)), v356);
																		v375 = bsl_r(v372, v367, v357);
																		(v355, v356, v357) = (v362, v374, v375);
																		continue 'l58;
																	} else {
																		(v378, v379, v380) = (v312, v356, v118);
																		break 'b66;
																	}
																} else {
																	(v378, v379, v380) = (v312, v356, v118);
																	break 'b66;
																}
															}
															'l66: loop {
																'b74: {
																	v381 = any(&v378);
																	if v381 {
																		v389 = clt_r(v379, v380);
																		v390 = and_r(v378, v389);
																		v391 = any(&v390);
																		if v391 {
																			v395 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v379, v380).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																			v396 = ibae4f2dfbf03480e(cx, fp.wrapping_add(9728), v390, a0, v77, v395, v306);
																			v398 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v396.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																			v399 = and_r(v390, v398);
																			v400 = bic_r(v390, v398);
																			v402 = bsl_r(v399, add_r(v395, splat(1u32 as u32)), v379);
																			v403 = bsl_r(v400, v395, v380);
																			(v378, v379, v380) = (v390, v402, v403);
																			continue 'l66;
																		} else {
																			break 'b74;
																		}
																	} else {
																		break 'b74;
																	}
																}
																v385 = bsl_r(v312, add_r(v297, sub_r(v379, v356)), v297);
																v386 = orr_r(v298, v312);
																(v350, v351) = (v386, v385);
																break 'b59;
															}
														}
													} else {
														(v350, v351) = (v298, v297);
														break 'b59;
													}
												}
												v352 = bic_r(v299, v350);
												v353 = any(&v352);
												if v353 {
													v406 = fla((fp as u64).wrapping_add(9728), 80);
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v352, 80);
													v408 = fla((fp as u64).wrapping_add(9792), 80);
													v409 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v410 = v409;
													v411 = bic_r(v352, v410);
													v412 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v414 = lda_u32(add64(v412, splat64(36u64 as u64)), v411);
													v415 = bsl_r(v411, v414, splat(0u32 as u32));
													(v418, v419, v420) = (v352, 0u32, splat(4294967295u32 as u32));
													'l67: loop {
														'b77: {
															v421 = any(&v418);
															if v421 {
																v425 = clt_r(splat(v419 as u32), v415);
																v428 = and_r(v425, ceq_r(v420, splat(4294967295u32 as u32)));
																v429 = and_r(v418, v428);
																v430 = any(&v429);
																if v430 {
																	v433 = ic20a5ce629f1123d(cx, fp.wrapping_add(9728), v429, v77, v419);
																	v435 = lda_u32(add64(v433, splat64(4u64 as u64)), v429);
																	v436 = ceq_r(v435, splat(2u32 as u32));
																	v437 = v436;
																	v438 = and_r(v429, v437);
																	v440 = lda_u32(add64(v433, splat64(0u64 as u64)), v438);
																	v441 = lda_u32(v257, v438);
																	v443 = and_r(v436, cge_r(v440, v441));
																	(v446, v447, v448) = (v429, 0u32, v443);
																	'l78: loop {
																		'b87: {
																			v449 = any(&v446);
																			if v449 {
																				v458 = lda_u32(v257, v446);
																				v461 = and_r(clt_r(splat(v447 as u32), v458), v448);
																				v462 = and_r(v446, v461);
																				v463 = any(&v462);
																				if v463 {
																					v466 = add64(v433, splat64(8u64 as u64));
																					v470 = lda_u16(add64(v466, splat64(((2u32.wrapping_mul(v447) as u64)) as u64)), v462);
																					v471 = v470;
																					v473 = lda_u64(add64(a0, splat64(280u64 as u64)), v462);
																					v475 = (4u32.wrapping_mul(v447) as u64);
																					v480 = bsl_r(v462, ceq_r(v471, and_r((lo::<2, 4>(shr64(v473, (v475 as u32) % 64))), splat(15u32 as u32))), v448);
																					if v463 {
																						v483 = v447.wrapping_add(1u32);
																						(v446, v447, v448) = (v462, v483, v480);
																						continue 'l78;
																					} else {
																						v451 = v480;
																						break 'b87;
																					}
																				} else {
																					v451 = v448;
																					break 'b87;
																				}
																			} else {
																				v451 = v448;
																				break 'b87;
																			}
																		}
																		'b98: {
																			v453 = ceq_r(v451, R([vdupq_n_u32(0); 2]));
																			v454 = and_r(v429, v453);
																			v455 = bic_r(v429, v454);
																			v456 = any(&v455);
																			if v456 {
																				if6bcd88350dd6b61(cx, fp.wrapping_add(9728), v455, a0, v433);
																				v487 = lda_u32(v280, v455);
																				v488 = lda_u32(v282, v455);
																				v490 = bsl_r(v455, sub_r(v487, v488), v420);
																				v493 = v490;
																				break 'b98;
																			} else {
																				v493 = v420;
																				break 'b98;
																			}
																		}
																		if v430 {
																			v495 = v419.wrapping_add(1u32);
																			(v418, v419, v420) = (v429, v495, v493);
																			continue 'l67;
																		} else {
																			v423 = v493;
																			break 'b77;
																		}
																	}
																} else {
																	v423 = v420;
																	break 'b77;
																}
															} else {
																v423 = v420;
																break 'b77;
															}
														}
														if v353 {
															'b90: {
																v498 = ceq_r(v423, splat(4294967295u32 as u32));
																v499 = v498;
																v500 = and_r(v352, v499);
																v501 = lda_u32(v257, v500);
																v503 = and_r(v498, ceq_r(v501, splat(1u32 as u32)));
																v505 = and_r(v503, ne64(v115, splat64(0u64 as u64)));
																v508 = and_r(v505, cne_r(v116, splat(2u32 as u32)));
																v509 = and_r(v352, v508);
																v510 = any(&v509);
																if v510 {
																	v514 = lda_u64(add64(a0, splat64(280u64 as u64)), v509);
																	v518 = i2859f4fe16c9440d(cx, fp.wrapping_add(9728), v509, v115, and_r((lo::<2, 4>(shr64(v514, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v520 = v518;
																	v522 = ne64(v520, splat64(0u64 as u64));
																	v523 = and_r(v509, v522);
																	v524 = any(&v523);
																	if v524 {
																		'b99: {
																			v537 = fla((fp as u64).wrapping_add(8192), 4);
																			v538 = i3275367ae6c266f9(cx, fp.wrapping_add(9728), v523, a0, 0u32);
																			v539 = fla((fp as u64).wrapping_add(8448), 4);
																			v540 = (l64(v520)[first(&v523) & 7] as u64);
																			v542 = eq64(v520, splat64(v540 as u64));
																			v543 = bic_r(v523, v542);
																			v544 = any(&v543);
																			if v544 {
																				ide2cbf0e76d6c352(cx, fp.wrapping_add(9728), v523, v520, v538);
																				v548 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v523, 8);
																				break 'b99;
																			} else {
																				ic974e9e0a825c518(cx, fp.wrapping_add(9728), v523, v540, v538);
																				v552 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v523, 8);
																				break 'b99;
																			}
																		}
																		cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(8448), &v523, 8);
																		v556 = fla((fp as u64).wrapping_add(8320), 4);
																		v557 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v558 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v560 = bsl_r(v523, sub_r(v557, v558), v423);
																		v527 = v560;
																		break 'b90;
																	} else {
																		v527 = v423;
																		break 'b90;
																	}
																} else {
																	v527 = v423;
																	break 'b90;
																}
															}
															cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v352, 80);
															v529 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
															v530 = v529;
															v531 = bic_r(v352, v530);
															v532 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
															v534 = lda_u32(add64(v532, splat64(36u64 as u64)), v531);
															v535 = bsl_r(v531, v534, splat(0u32 as u32));
															(v562, v563, v564) = (v352, 0u32, v527);
															'l97: loop {
																'b106: {
																	v565 = any(&v562);
																	if v565 {
																		v575 = clt_r(splat(v563 as u32), v535);
																		v578 = and_r(v575, ceq_r(v564, splat(4294967295u32 as u32)));
																		v579 = and_r(v562, v578);
																		v580 = any(&v579);
																		if v580 {
																			v583 = ic20a5ce629f1123d(cx, fp.wrapping_add(9728), v579, v77, v563);
																			v585 = lda_u32(add64(v583, splat64(4u64 as u64)), v579);
																			v586 = ceq_r(v585, splat(0u32 as u32));
																			v587 = v586;
																			v588 = and_r(v579, v587);
																			v590 = lda_u32(add64(v583, splat64(0u64 as u64)), v588);
																			v591 = lda_u32(v257, v588);
																			v593 = and_r(v586, ceq_r(v590, v591));
																			(v596, v597, v598) = (v579, 0u32, v593);
																			'l107: loop {
																				'b112: {
																					v599 = any(&v596);
																					if v599 {
																						v608 = lda_u32(v257, v596);
																						v611 = and_r(clt_r(splat(v597 as u32), v608), v598);
																						v612 = and_r(v596, v611);
																						v613 = any(&v612);
																						if v613 {
																							v616 = add64(v583, splat64(8u64 as u64));
																							v620 = lda_u16(add64(v616, splat64(((2u32.wrapping_mul(v597) as u64)) as u64)), v612);
																							v621 = v620;
																							v623 = lda_u64(add64(a0, splat64(280u64 as u64)), v612);
																							v625 = (4u32.wrapping_mul(v597) as u64);
																							v630 = bsl_r(v612, ceq_r(v621, and_r((lo::<2, 4>(shr64(v623, (v625 as u32) % 64))), splat(15u32 as u32))), v598);
																							if v613 {
																								v633 = v597.wrapping_add(1u32);
																								(v596, v597, v598) = (v612, v633, v630);
																								continue 'l107;
																							} else {
																								v601 = v630;
																								break 'b112;
																							}
																						} else {
																							v601 = v598;
																							break 'b112;
																						}
																					} else {
																						v601 = v598;
																						break 'b112;
																					}
																				}
																				'b118: {
																					v603 = ceq_r(v601, R([vdupq_n_u32(0); 2]));
																					v604 = and_r(v579, v603);
																					v605 = bic_r(v579, v604);
																					v606 = any(&v605);
																					if v606 {
																						(v640, v641, v642) = (v605, 0u32, splat64(2611923443488327891u64 as u64));
																						'l117: loop {
																							'b125: {
																								v643 = any(&v640);
																								if v643 {
																									v650 = lda_u32(v257, v640);
																									v652 = clt_r(splat(v641 as u32), v650);
																									v653 = and_r(v640, v652);
																									v654 = any(&v653);
																									if v654 {
																										v657 = i3275367ae6c266f9(cx, fp.wrapping_add(9728), v653, a0, v641);
																										v659 = i39677bf322b423d6(cx, fp.wrapping_add(9728), v653, v113, 0u32, v642, v657);
																										v660 = bsl_w(v653, v659, v642);
																										if v654 {
																											v663 = v641.wrapping_add(1u32);
																											(v640, v641, v642) = (v653, v663, v660);
																											continue 'l117;
																										} else {
																											v645 = v660;
																											break 'b125;
																										}
																									} else {
																										v645 = v642;
																										break 'b125;
																									}
																								} else {
																									v645 = v642;
																									break 'b125;
																								}
																							}
																							v646 = i9e3177730ae5fc3d(cx, fp.wrapping_add(9728), v605, v113, 0u32, v563, v645);
																							v648 = bsl_r(v605, (lo::<2, 4>(v646)), v564);
																							v638 = v648;
																							break 'b118;
																						}
																					} else {
																						v638 = v564;
																						break 'b118;
																					}
																				}
																				if v580 {
																					v666 = v563.wrapping_add(1u32);
																					(v562, v563, v564) = (v579, v666, v638);
																					continue 'l97;
																				} else {
																					v567 = v638;
																					break 'b106;
																				}
																			}
																		} else {
																			v567 = v564;
																			break 'b106;
																		}
																	} else {
																		v567 = v564;
																		break 'b106;
																	}
																}
																v569 = ceq_r(v567, splat(4294967295u32 as u32));
																v570 = bic_r(v352, v569);
																v573 = bsl_r(v352, add_r(v351, bsl_r(v570, v567, v122)), v351);
																(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v573);
																continue 'l3;
															}
														} else {
															(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v351);
															continue 'l3;
														}
													}
												} else {
													(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v351);
													continue 'l3;
												}
											}
										} else {
											(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v297);
											continue 'l3;
										}
									} else {
										(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v286);
										continue 'l3;
									}
								} else {
									(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v146);
									continue 'l3;
								}
							} else {
								(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v146);
								continue 'l3;
							}
						} else {
							(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v68);
							continue 'l3;
						}
					} else {
						v55 = v68;
						break 'b4;
					}
				} else {
					v55 = v68;
					break 'b4;
				}
			}
		} else {
			v53 = ib2eb7aa33d381ef0(cx, fp.wrapping_add(0), v11, v44);
			v55 = v53;
			break 'b4;
		}
	}
	return v55;
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i162d5b2ac4250e0a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v33: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		if ((a1 == 4294967295u32)) {
			v33 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v11 = fla((fp as u64).wrapping_add(6400), 368);
			v12 = fla((fp as u64).wrapping_add(37632), 368);
			v13 = (fp as u64).wrapping_add(49408);
			i1d50410f4f32d4e1(cx, fp.wrapping_add(73216), v1, a0, a1);
			v15 = (fp as u64).wrapping_add(91136);
			core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(37632), iota(0), 368), [(v13 as u64); 8], &v1, 368);
			v18 = fla((fp as u64).wrapping_add(37936), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
			v20 = fla((fp as u64).wrapping_add(37912), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
			v22 = fla((fp as u64).wrapping_add(37896), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 368)) as *mut u8);
			v24 = fla((fp as u64).wrapping_add(37904), 368);
			stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(37904)).wrapping_add(j as u64 * 368)) as *mut u8);
			v26 = fla((fp as u64).wrapping_add(61440), 368);
			cpyb((fp as u64).wrapping_add(61440), (fp as u64).wrapping_add(37632), &v1, 368);
			v28 = fla((fp as u64).wrapping_add(18176), 368);
			cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(61440), &v1, 368);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18176), &v1, 368);
			v31 = ib5491936d85f7c82(cx, fp.wrapping_add(30720), v1, v11);
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `runs_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i16ac204cdd657e7e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ldg_u64_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

