//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `semi_change_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0acfbb3dae67df27(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	idf6df137ba70a3ec(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0af1f38df9f5d1e3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>, a4: u32, a5: u64) {
	let mut v14: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v105: u64;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v120: u32;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v186: R<4>;
	let mut v190: u64;
	let mut v193: R<2>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v223: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v274: u32;
	let mut v282: u32;
	let mut v290: u32;
	let mut v293: u64;
	let mut v294: R<4>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v306: u32;
	let mut v314: u32;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v324: R<2>;
	let mut v328: u64;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v334: R<2>;
	let mut v336: R<2>;
	v14 = k;
	v40 = add64(a0, splat64(184u64 as u64));
	v41 = lda_u64(v40, v14);
	v43 = lda_u32(add64(v41, splat64(0u64 as u64)), v14);
	v44 = lda_u64(a1, v14);
	v46 = lda_u32(add64(v44, splat64(0u64 as u64)), v14);
	v47 = lda_u64(a1, v14);
	v49 = lda_u32(add64(v47, splat64(4u64 as u64)), v14);
	v50 = sub_r(v46, v49);
	(v52, v53) = (v14, 0u32);
	'l1: loop {
		'b6: {
			v54 = any(&v52);
			if v54 {
				v98 = clt_r(splat(v53 as u32), v43);
				v99 = and_r(v52, v98);
				v100 = any(&v99);
				if v100 {
					v103 = fla((cx.fp as u64).wrapping_add(13824), 64);
					v105 = ((v53 as u64)).wrapping_mul(4u64);
					v106 = add64(v103, splat64(v105 as u64));
					v107 = lda_u64(v40, v99);
					v111 = lda_u8(add64(v107, splat64(((32u32.wrapping_add(v53) as u64)) as u64)), v99);
					v114 = ceq_r(v111, splat(1u32 as u32));
					v115 = bic_r(v99, v114);
					{ let i = words2(iota(0)); stj_u32(v99, bsl_r(v115, splat(65540u32 as u32), splat(8u32 as u32)), |j| (((cx.fp as u64).wrapping_add(13824).wrapping_add((v105 as u64))).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					if v100 {
						v120 = v53.wrapping_add(1u32);
						(v52, v53) = (v99, v120);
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
		v56 = (cx.fp as u64).wrapping_add(15872);
		core::ptr::write_bytes((v56 as u64) as *mut u8, 0, 24);
		(((v56 as u64)) as *mut u32).write_unaligned(65540u32);
		v59 = (cx.fp as u64).wrapping_add(15876);
		(((v59 as u64)) as *mut u32).write_unaligned(8u32);
		v61 = (cx.fp as u64).wrapping_add(15880);
		(((v61 as u64)) as *mut u32).write_unaligned(4u32);
		v63 = (cx.fp as u64).wrapping_add(15884);
		(((v63 as u64)) as *mut u32).write_unaligned(4u32);
		v65 = (cx.fp as u64).wrapping_add(15888);
		(((v65 as u64)) as *mut u32).write_unaligned(4u32);
		v67 = (cx.fp as u64).wrapping_add(15892);
		(((v67 as u64)) as *mut u32).write_unaligned(4u32);
		v69 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::write_bytes((v69 as u64) as *mut u8, 0, 8);
		(((v69 as u64)) as *mut u32).write_unaligned(65540u32);
		v72 = (cx.fp as u64).wrapping_add(16644);
		(((v72 as u64)) as *mut u32).write_unaligned(4u32);
		v74 = fla((cx.fp as u64).wrapping_add(13824), 64);
		v75 = lda_u64(v40, v14);
		v77 = lda_u8(add64(v75, splat64(48u64 as u64)), v14);
		v78 = v77;
		v79 = (words2(v43)[first(&v14) & 7] as u32);
		v80 = (words2(v78)[first(&v14) & 7] as u32);
		v81 = (words2(v49)[first(&v14) & 7] as u32);
		v82 = i309dc7e81f24dae9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v74, v79, v80, v81);
		v83 = (words2(v46)[first(&v14) & 7] as u32);
		v84 = if0162a19110fa729(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v56, 6u32, 0u32, v83);
		v85 = (words2(v50)[first(&v14) & 7] as u32);
		v86 = if0162a19110fa729(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v14, a2, a5, 1u32, v69, 2u32, 0u32, v85);
		v87 = ceq_r(v82, splat(4294967295u32 as u32));
		v89 = orr_r(v87, ceq_r(v84, splat(4294967295u32 as u32)));
		v92 = orr_r(v89, ceq_r(v86, splat(4294967295u32 as u32)));
		v93 = and_r(v14, v92);
		v94 = bic_r(v14, v93);
		v95 = any(&v94);
		if v95 {
			'b15: {
				v123 = add64(a0, splat64(200u64 as u64));
				v124 = lda_u32(v123, v94);
				v126 = cne_r(v124, splat(4294967295u32 as u32));
				v127 = and_r(v94, v126);
				v128 = any(&v127);
				if v128 {
					'b16: {
						v131 = fla((cx.fp as u64).wrapping_add(17664), 80);
						v132 = lda_u32(v123, v127);
						v133 = fla((cx.fp as u64).wrapping_add(20224), 80);
						v134 = (l64(a0)[first(&v127) & 7] as u64);
						v136 = eq64(a0, splat64(v134 as u64));
						v137 = bic_r(v127, v136);
						v138 = any(&v137);
						if v138 {
							idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v127, a0, v132);
							v149 = fla((cx.fp as u64).wrapping_add(34304), 80);
							cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(34304), &v127, 80);
							break 'b16;
						} else {
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v127, v134, v132);
							v153 = fla((cx.fp as u64).wrapping_add(34304), 80);
							cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(34304), &v127, 80);
							break 'b16;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(20224), &v127, 80);
					v157 = lda_u32(v123, v127);
					v158 = lda_u32(v123, v127);
					v159 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v127, a0, v158);
					v161 = lda_u64(add64(v159, splat64(336u64 as u64)), v127);
					v162 = lo::<2, 4>(v161);
					v163 = fla((cx.fp as u64).wrapping_add(17712), 80);
					v164 = ld_u32(((cx.fp as u64).wrapping_add(17712)) as *const u8, iota(0), 80);
					v165 = add_r(v82, splat(8u32 as u32));
					{ let i = words2(v165); stj_u32(v127, v164, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v169 = add_r(v82, splat(208u32 as u32));
					{ let i = words2(v169); stj_u32(v127, v157, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v173 = add_r(v82, splat(144u32 as u32));
					v175 = add64(splat64(a2 as u64), cat_w(v173, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v173); stj_u64(v127, cat_w(v162, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v178 = add_r(v82, splat(4u32 as u32));
					v180 = add64(splat64(a2 as u64), cat_w(v178, R([vdupq_n_u32(0); 2])));
					v181 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v127, v178), 1);
					{ let i = words2(v178); stj_u32(v127, orr_r(v181, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v141 = fla((cx.fp as u64).wrapping_add(17664), 216);
				v142 = (l64(a0)[first(&v94) & 7] as u64);
				v144 = eq64(a0, splat64(v142 as u64));
				v145 = bic_r(v94, v144);
				v146 = any(&v145);
				if v146 {
					i001ef22b1f105af1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v94, a0);
					v186 = fla((cx.fp as u64).wrapping_add(40960), 216);
					cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(40960), &v94, 216);
					break 'b19;
				} else {
					ie0484ca9ff145e3f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v94, v142);
					v190 = (cx.fp as u64).wrapping_add(40960);
					cpy(at((cx.fp as u64).wrapping_add(17664), iota(0), 216), [(v190 as u64); 8], &v94, 216);
					break 'b19;
				}
			}
			'b22: {
				v193 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 216);
				v194 = (((cx.fp as u64).wrapping_add(17664).wrapping_add(first(&v94) as u64 * 216)) as *const u32).read_unaligned();
				v195 = i029ca13ace253b2b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v94, a2, a5, 1u32, v82, v194, true);
				v196 = ceq_r(v195, R([vdupq_n_u32(0); 2]));
				v197 = v196;
				v198 = bic_r(v94, v197);
				v199 = any(&v198);
				if v199 {
					v201 = i029ca13ace253b2b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v198, a2, a5, 1u32, v84, 0u32, false);
					v203 = bsl_r(v198, ceq_r(v201, R([vdupq_n_u32(0); 2])), v196);
					v206 = v203;
					break 'b22;
				} else {
					v206 = v196;
					break 'b22;
				}
			}
			'b25: {
				v207 = v206;
				v208 = bic_r(v94, v207);
				v209 = any(&v208);
				if v209 {
					v211 = i029ca13ace253b2b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v208, a2, a5, 1u32, v86, 0u32, false);
					v213 = bsl_r(v208, ceq_r(v211, R([vdupq_n_u32(0); 2])), v206);
					v216 = v213;
					break 'b25;
				} else {
					v216 = v206;
					break 'b25;
				}
			}
			v217 = v216;
			v218 = and_r(v94, v217);
			v219 = orr_r(v93, v218);
			v220 = bic_r(v94, v219);
			v221 = any(&v220);
			if v221 {
				'b30: {
					v223 = lda_u64(v40, v220);
					v225 = lda_u32(add64(v223, splat64(12u64 as u64)), v220);
					v226 = cne_r(v225, splat(0u32 as u32));
					v227 = ceq_r(v226, R([vdupq_n_u32(0); 2]));
					v228 = v227;
					v229 = and_r(v220, v228);
					v230 = any(&v229);
					if v230 {
						v233 = (words2(v49)[first(&v229) & 7] as u32);
						v234 = i9aba7fcfc56ff24c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v229, a2, a5, 1u32, v82, v233);
						v236 = bsl_r(v229, ceq_r(v234, R([vdupq_n_u32(0); 2])), v227);
						v239 = v236;
						break 'b30;
					} else {
						v239 = v227;
						break 'b30;
					}
				}
				'b33: {
					v240 = v239;
					v241 = bic_r(v220, v240);
					v242 = any(&v241);
					if v242 {
						v244 = (words2(v50)[first(&v241) & 7] as u32);
						v245 = i9aba7fcfc56ff24c(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v241, a2, a5, 1u32, v86, v244);
						v247 = bsl_r(v241, ceq_r(v245, R([vdupq_n_u32(0); 2])), v239);
						v250 = v247;
						break 'b33;
					} else {
						v250 = v239;
						break 'b33;
					}
				}
				v251 = v250;
				v252 = and_r(v220, v251);
				v253 = orr_r(v219, v252);
				v254 = bic_r(v220, v253);
				v255 = any(&v254);
				if v255 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v263 = a2.wrapping_add(336u64);
						(((v263 as u64)) as *mut u64).write_unaligned((l64(cat_w(v82, R([vdupq_n_u32(0); 2])))[last(&v254)] as u64));
						v266 = a2.wrapping_add(344u64);
						(((v266 as u64)) as *mut u64).write_unaligned((l64(cat_w(v84, R([vdupq_n_u32(0); 2])))[last(&v254)] as u64));
						v269 = a2.wrapping_add(352u64);
						(((v269 as u64)) as *mut u64).write_unaligned((l64(cat_w(v86, R([vdupq_n_u32(0); 2])))[last(&v254)] as u64));
						if v255 {
							v274 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v274 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v255 {
									v282 = v274.wrapping_add(4u32);
									if v255 {
										if ((v282 < 432u32)) {
											v274 = v282;
											continue 'l38;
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
						} else {
							break 'b39;
						}
					}
					'b47: {
						if v255 {
							v290 = 0u32;
							'l46: loop {
								v293 = a2.wrapping_add(((432u32.wrapping_add(v290) as u64)));
								v294 = lda_u64(v40, v254);
								v297 = lda_u32(add64(v294, splat64(((v290 as u64)) as u64)), v254);
								(((v293 as u64)) as *mut u32).write_unaligned((words2(v297)[last(&v254)] as u32));
								if v255 {
									v306 = v290.wrapping_add(4u32);
									if v255 {
										if ((v306 < 128u32)) {
											v290 = v306;
											continue 'l46;
										} else {
											break 'b47;
										}
									} else {
										break 'b47;
									}
								} else {
									break 'b47;
								}
							}
						} else {
							break 'b47;
						}
					}
					'b58: {
						v300 = v226;
						v301 = and_r(v254, v300);
						v302 = any(&v301);
						if v302 {
							v314 = (words2(v49)[first(&v301) & 7] as u32);
							v315 = i3a8e2f35261e0b19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v301, a0, a2, v314, a5);
							v317 = ceq_r(v315, splat(4294967295u32 as u32));
							v318 = and_r(v301, v317);
							v319 = orr_r(v253, v318);
							v320 = bic_r(v301, v319);
							v321 = any(&v320);
							if v321 {
								v328 = a2.wrapping_add(392u64);
								(((v328 as u64)) as *mut u64).write_unaligned((l64(cat_w(v315, R([vdupq_n_u32(0); 2])))[last(&v320)] as u64));
								v324 = v319;
								break 'b58;
							} else {
								v324 = v319;
								break 'b58;
							}
						} else {
							v324 = v253;
							break 'b58;
						}
					}
					v325 = bic_r(v254, v324);
					v326 = any(&v325);
					if v326 {
						v334 = lda_u32(add64(a3, splat64(32u64 as u64)), v325);
						v336 = ic2f5eafc92fb50b9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v325, a5, a4, cat_w(v334, R([vdupq_n_u32(0); 2])));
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

/// `merge_place_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b2df8ed6469138d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v38: u32;
	let mut v35: u64;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		i08f9df1af693902d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		i6f2528b792f47472(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(20748);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `wave_join_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b4964c5ef898166(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i476e5b57d26c6e4f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_value`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b901554feccd2bf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	'b5: {
		v1 = k;
		v15 = and_r(a5, splat(255u32 as u32));
		v17 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = ceq_r(v17, splat(255u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = ceq_r(v17, splat(6u32 as u32));
				v29 = orr_r(v26, ceq_r(v15, splat(255u32 as u32)));
				v30 = bic_r(v23, v29);
				v31 = any(&v30);
				if v31 {
					v36 = add_r(splat(4u32 as u32), v15);
					v38 = lda_u32(add64(a3, splat64(324u64 as u64)), v30);
					v45 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v38, a4), v36))), R([vdupq_n_u32(0); 2]))), v30);
					v46 = bsl_r(v30, v45, splat(0u32 as u32));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = i2dcf3822a47935d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v23, a0, a1, a2, v17, v49, v19);
			v51 = bsl_w(v23, v50, a2);
			v34 = v51;
			break 'b5;
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b9201c704cdb154(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b3: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i185960f8fc1070ab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = (v23 as u32);
		if ((v24 != 255u32)) {
			v29 = splat(v24 as u32);
			break 'b3;
		} else {
			(v31, v32, v33) = (v0, v0, splat(v14 as u32));
			'l4: loop {
				v34 = any(&v31);
				if v34 {
					v36 = iota(cx.lid0 % 32);
					v37 = (words2(v36)[first(&v31) & 7] as u32);
					v39 = ceq_r(v36, splat(v37 as u32));
					v40 = and_r(v31, v39);
					v41 = i2a778c0558adeb52(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v40, a0, a1, a2, a6, a7);
					v42 = bsl_r(v40, splat(v41 as u32), v33);
					v43 = bic_r(v31, v40);
					(v31, v32, v33) = (v43, v40, v42);
					continue 'l4;
				} else {
					v29 = v33;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c14940c01a64901(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v21));
		v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v25), 1);
		v29 = add_r(v28, splat(20u32 as u32));
		v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v29), 1);
		v34 = ceq_r(v32, splat(0u32 as u32));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v21, a4);
			v39 = add_r(v38, splat(4u32 as u32));
			v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
			v43 = ia3a41aa1ee65f989(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a1, v42);
			v44 = bsl_r(v35, v43, splat(4294967295u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `rl_head`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c7ecd8476d1d252(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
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
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `k0_pass_stmts`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c8f4efddb62edbe(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i1b4072db3a760de6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `replaced_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0cadc5291789ed0a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v146: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v75: R<2>;
	let mut v154: R<2>;
	let mut v196: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v156: u32;
	let mut v161: u64;
	let mut v162: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v95: R<2>;
	let mut v157: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v175: u32;
	let mut v218: R<2>;
	let mut v103: R<2>;
	let mut v143: R<2>;
	let mut v224: R<4>;
	let mut v228: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v237: bool;
	let mut v313: R<2>;
	let mut v306: R<4>;
	let mut v308: R<4>;
	let mut v311: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v231: R<2>;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v317: R<2>;
	let mut v135: u32;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v318: bool;
	let mut v254: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v260: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v403: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v262: R<2>;
	let mut v302: R<2>;
	let mut v405: u32;
	let mut v410: R<2>;
	let mut v412: u64;
	let mut v413: R<2>;
	let mut v333: R<4>;
	let mut v335: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v280: u64;
	let mut v281: R<2>;
	let mut v406: R<2>;
	let mut v407: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v270: R<4>;
	let mut v272: R<4>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v426: u32;
	let mut v349: R<2>;
	let mut v294: u32;
	let mut v355: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v357: R<2>;
	let mut v397: u32;
	let mut v359: R<2>;
	let mut v360: u32;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: u64;
	let mut v376: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<4>;
	let mut v365: R<4>;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v389: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 2]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									i3b5c4faed2f7b590(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, splat(a1 as u32), a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72) = (v40, v67, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v73 = any(&v70);
											if v73 {
												v81 = cne_r(v71, splat(4294967295u32 as u32));
												v82 = and_r(v70, v81);
												v83 = any(&v82);
												if v83 {
													'b45: {
														v86 = i994a1e487bdf7a27(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v82, a0, a1, v71, a2, a3, a5);
														v87 = v86;
														v88 = and_r(v82, v87);
														v89 = any(&v88);
														if v89 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v89 {
																			if ((0u32 < a4)) {
																				(v105, v106) = (v88, 0u32);
																				'l69: loop {
																					v107 = add_r(a7, v72);
																					v108 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v105, a0, splat(a1 as u32), v71);
																					v109 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v105, a0, v108);
																					v111 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v105, 80);
																					v113 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v105, v109, v71, splat(v106 as u32));
																					id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v105, a6, v107, v106, v113);
																					v115 = bic_r(v105, v29);
																					v116 = any(&v115);
																					if v116 {
																						v135 = v106.wrapping_add(1u32);
																						if v116 {
																							if ((v135 < a4)) {
																								(v105, v106) = (v115, v135);
																								continue 'l69;
																							} else {
																								break 'b63;
																							}
																						} else {
																							break 'b63;
																						}
																					} else {
																						break 'b63;
																					}
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v118 = bic_r(v88, v29);
																	v119 = add_r(a7, v72);
																	v121 = (((base_on(&v118, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v122 = mul_r(splat(4u32 as u32), v119);
																	{ let i = words2(v122); stj_u32(v118, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v121 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v118, a6, v119, (-1i64 as i32));
																	v101 = v118;
																	break 'b54;
																} else {
																	v101 = v88;
																	break 'b54;
																}
															}
															v103 = bsl_r(v101, add_r(v72, splat(1u32 as u32)), v72);
															v95 = v103;
															break 'b45;
														} else {
															v95 = v72;
															break 'b45;
														}
													}
													v96 = bic_r(v82, v29);
													v97 = any(&v96);
													if v97 {
														v143 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v96, v61);
														(v70, v71, v72) = (v96, v143, v95);
														continue 'l18;
													} else {
														v75 = v95;
														break 'b31;
													}
												} else {
													v75 = v72;
													break 'b31;
												}
											} else {
												v75 = v72;
												break 'b31;
											}
										}
										v76 = bic_r(v40, v29);
										v77 = bsl_r(v76, v75, splat(0u32 as u32));
										v78 = orr_r(v29, v76);
										(v49, v50) = (v78, v77);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v146 = (a1 == 4294967295u32);
				if v146 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v156 = 0u32;
										'l39: loop {
											v157 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a2, a3, v156);
											id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a6, a7, v156, v157);
											if v52 {
												v175 = v156.wrapping_add(1u32);
												if v52 {
													if ((v175 < a4)) {
														v156 = v175;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v161 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v162 = mul_r(splat(4u32 as u32), a7);
							{ let i = words2(v162); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v161 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v154 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v154;
					break 'b5;
				} else {
					if v52 {
						v183 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v184 = fla((cx.fp as u64).wrapping_add(18688), 352);
						i3b5c4faed2f7b590(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, splat(a1 as u32), a2, a3, a5);
						v186 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v189 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v183);
						(v192, v193, v194, v195) = (v51, v189, v50, v49);
						'l28: loop {
							'b42: {
								v196 = any(&v192);
								if v196 {
									v204 = cne_r(v193, splat(4294967295u32 as u32));
									v205 = and_r(v192, v204);
									v206 = any(&v205);
									if v206 {
										v209 = i994a1e487bdf7a27(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v205, a0, a1, v193, a2, a3, a4);
										v210 = v209;
										v211 = and_r(v205, v210);
										v212 = bsl_r(v211, splat(0u32 as u32), v194);
										v213 = orr_r(v195, v211);
										v214 = bic_r(v205, v213);
										v215 = any(&v214);
										if v215 {
											v218 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v214, v183);
											(v192, v193, v194, v195) = (v214, v218, v212, v213);
											continue 'l28;
										} else {
											(v198, v199) = (v213, v212);
											break 'b42;
										}
									} else {
										(v198, v199) = (v195, v194);
										break 'b42;
									}
								} else {
									(v198, v199) = (v195, v194);
									break 'b42;
								}
							}
							v200 = bic_r(v51, v198);
							v201 = any(&v200);
							if v201 {
								'b77: {
									if ((a5 > 0u32)) {
										v224 = fla((cx.fp as u64).wrapping_add(30208), 352);
										i3b5c4faed2f7b590(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v200, a0, splat(a1 as u32), a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v200, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v200, 352);
										v228 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v200, v183);
										(v234, v235, v236) = (v200, v228, splat(0u32 as u32));
										'l66: loop {
											v237 = any(&v234);
											if v237 {
												v240 = cne_r(v235, splat(4294967295u32 as u32));
												v241 = and_r(v234, v240);
												v242 = any(&v241);
												if v242 {
													'b91: {
														v245 = i994a1e487bdf7a27(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v241, a0, a1, v235, a2, a3, a5);
														v246 = v245;
														v247 = and_r(v241, v246);
														v248 = any(&v247);
														if v248 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v248 {
																			if ((0u32 < a4)) {
																				(v264, v265) = (v247, 0u32);
																				'l112: loop {
																					v266 = add_r(a7, v236);
																					v267 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v264, a0, splat(a1 as u32), v235);
																					v268 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v264, a0, v267);
																					v270 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v264, 80);
																					v272 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v264, v268, v235, splat(v265 as u32));
																					id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v264, a6, v266, v265, v272);
																					v274 = bic_r(v264, v198);
																					v275 = any(&v274);
																					if v275 {
																						v294 = v265.wrapping_add(1u32);
																						if v275 {
																							if ((v294 < a4)) {
																								(v264, v265) = (v274, v294);
																								continue 'l112;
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
																		} else {
																			break 'b109;
																		}
																	}
																	v277 = bic_r(v247, v198);
																	v278 = add_r(a7, v236);
																	v280 = (((base_on(&v277, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v281 = mul_r(splat(4u32 as u32), v278);
																	{ let i = words2(v281); stj_u32(v277, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v280 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v277, a6, v278, (-1i64 as i32));
																	v260 = v277;
																	break 'b99;
																} else {
																	v260 = v247;
																	break 'b99;
																}
															}
															v262 = bsl_r(v260, add_r(v236, splat(1u32 as u32)), v236);
															v254 = v262;
															break 'b91;
														} else {
															v254 = v236;
															break 'b91;
														}
													}
													v255 = bic_r(v241, v198);
													v256 = any(&v255);
													if v256 {
														v302 = i99ca48ddd71ebdc6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v255, v183);
														(v234, v235, v236) = (v255, v302, v254);
														continue 'l66;
													} else {
														v231 = v254;
														break 'b77;
													}
												} else {
													v231 = v236;
													break 'b77;
												}
											} else {
												v231 = v236;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v146 {
												v313 = splat(0u32 as u32);
												break 'b72;
											} else {
												v306 = fla((cx.fp as u64).wrapping_add(48384), 80);
												ibb01a748e291a2df(Cx { fp: cx.fp.wrapping_add(51712), ..cx }, v200, a0, a1);
												v308 = fla((cx.fp as u64).wrapping_add(60416), 80);
												cpyb((cx.fp as u64).wrapping_add(48384), (cx.fp as u64).wrapping_add(60416), &v200, 80);
												v311 = ld_u32(((cx.fp as u64).wrapping_add(48384).wrapping_add(48u64)) as *const u8, iota(0), 80);
												v313 = v311;
												break 'b72;
											}
										}
										(v315, v316, v317) = (v200, 0u32, splat(0u32 as u32));
										'l78: loop {
											v318 = any(&v315);
											if v318 {
												v321 = clt_r(splat(v316 as u32), v313);
												v322 = and_r(v315, v321);
												v323 = any(&v322);
												if v323 {
													'b111: {
														v326 = icfb7be0f9e7c4127(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v322, a0, a1, v316);
														v327 = cne_r(v326, splat(4294967295u32 as u32));
														v328 = v327;
														v329 = and_r(v322, v328);
														v330 = any(&v329);
														if v330 {
															v333 = fla((cx.fp as u64).wrapping_add(48896), 80);
															i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v329, a0, v326);
															v335 = fla((cx.fp as u64).wrapping_add(60928), 80);
															cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v329, 80);
															v337 = ie6d9e3f1d44bc9c8(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v329, splat64(a0 as u64), splat(a1 as u32), v326, v333, splat(v316 as u32));
															v338 = bsl_r(v329, v337, v327);
															v341 = v338;
															break 'b111;
														} else {
															v341 = v327;
															break 'b111;
														}
													}
													'b123: {
														v342 = v341;
														v343 = and_r(v322, v342);
														v344 = any(&v343);
														if v344 {
															'b130: {
																if ((a6 != 0u64)) {
																	'b137: {
																		if v344 {
																			if ((0u32 < a4)) {
																				(v359, v360) = (v343, 0u32);
																				'l138: loop {
																					v361 = add_r(a7, v317);
																					v362 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v359, a0, splat(a1 as u32), splat(v316 as u32));
																					v363 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v359, a0, v362);
																					v365 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v359, 80);
																					v367 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v359, v363, splat(v316 as u32), splat(v360 as u32));
																					id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v359, a6, v361, v360, v367);
																					v369 = bic_r(v359, v198);
																					v370 = any(&v369);
																					if v370 {
																						v389 = v360.wrapping_add(1u32);
																						if v370 {
																							if ((v389 < a4)) {
																								(v359, v360) = (v369, v389);
																								continue 'l138;
																							} else {
																								break 'b137;
																							}
																						} else {
																							break 'b137;
																						}
																					} else {
																						break 'b137;
																					}
																				}
																			} else {
																				break 'b137;
																			}
																		} else {
																			break 'b137;
																		}
																	}
																	v372 = bic_r(v343, v198);
																	v373 = add_r(a7, v317);
																	v375 = (((base_on(&v372, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v376 = mul_r(splat(4u32 as u32), v373);
																	{ let i = words2(v376); stj_u32(v372, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v375 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v372, a6, v373, (-1i64 as i32));
																	v355 = v372;
																	break 'b130;
																} else {
																	v355 = v343;
																	break 'b130;
																}
															}
															v357 = bsl_r(v355, add_r(v317, splat(1u32 as u32)), v317);
															v349 = v357;
															break 'b123;
														} else {
															v349 = v317;
															break 'b123;
														}
													}
													v350 = bic_r(v322, v198);
													v351 = any(&v350);
													if v351 {
														v397 = v316.wrapping_add(1u32);
														(v315, v316, v317) = (v350, v397, v349);
														continue 'l78;
													} else {
														v231 = v349;
														break 'b77;
													}
												} else {
													v231 = v317;
													break 'b77;
												}
											} else {
												v231 = v317;
												break 'b77;
											}
										}
									}
								}
								'b94: {
									if ((a6 != 0u64)) {
										'b104: {
											if v201 {
												if ((0u32 < a4)) {
													v405 = 0u32;
													'l110: loop {
														v406 = add_r(a7, v231);
														v407 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v200, a2, a3, v405);
														id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v200, a6, v406, v405, v407);
														if v201 {
															v426 = v405.wrapping_add(1u32);
															if v201 {
																if ((v426 < a4)) {
																	v405 = v426;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v410 = add_r(a7, v231);
										v412 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v413 = mul_r(splat(4u32 as u32), v410);
										{ let i = words2(v413); stj_u32(v200, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v412 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v200, a6, v410, (1i64 as i32));
										break 'b94;
									} else {
										break 'b94;
									}
								}
								v403 = bsl_r(v200, add_r(v231, splat(1u32 as u32)), v199);
								v44 = v403;
								break 'b5;
							} else {
								v44 = v199;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0cb41976d7591341(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			if8563c48286bdd7d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i78d9941430597ae6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			idafd1c53f6196484(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			ibfd85d83c2913b49(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0cc5b071ac1cf087(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i51cdc9ce8171d0e0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0cd1f2f3d8cabdb6(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v13: R<2>;
	let mut v25: R<2>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v77: bool;
	let mut v79: u64;
	let mut v80: u64;
	let mut v86: bool;
	let mut v89: u64;
	let mut v90: u64;
	let mut v98: u64;
	let mut v101: u64;
	let mut v138: u32;
	let mut v141: u32;
	let mut v142: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: bool;
	let mut v157: bool;
	let mut v105: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v111: u64;
	let mut v120: u64;
	let mut v121: i64;
	let mut v134: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v162: u8;
	let mut v163: u32;
	let mut v165: u64;
	let mut v169: bool;
	let mut v172: bool;
	let mut v144: u32;
	let mut v148: u32;
	let mut v145: u32;
	let mut v146: bool;
	let mut v149: u32;
	let mut v176: u32;
	let mut v177: bool;
	let mut v207: u32;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: bool;
	let mut v185: bool;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v217: u32;
	let mut v187: u64;
	let mut v188: u64;
	let mut v191: u8;
	let mut v192: u32;
	let mut v194: u64;
	let mut v200: bool;
	let mut v203: bool;
	let mut v221: u64;
	let mut v222: u64;
	let mut v241: u64;
	let mut v243: u64;
	let mut v244: bool;
	let mut v226: u64;
	let mut v227: u32;
	let mut v280: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v440: u32;
	let mut v441: u32;
	let mut v231: u64;
	let mut v233: u64;
	let mut v237: u64;
	let mut v451: u32;
	let mut v246: u64;
	let mut v247: i64;
	let mut v248: u64;
	let mut v250: u64;
	let mut v254: u64;
	let mut v256: i64;
	let mut v257: u64;
	let mut v263: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v283: u32;
	let mut v284: R<2>;
	let mut v444: u32;
	let mut v445: u32;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v285: u64;
	let mut v287: u32;
	let mut v289: u32;
	let mut v290: bool;
	let mut v447: u32;
	let mut v448: i32;
	let mut v420: u32;
	let mut v294: bool;
	let mut v296: bool;
	let mut v462: u32;
	let mut v465: u32;
	let mut v466: u32;
	let mut v423: bool;
	let mut v303: u32;
	let mut v304: bool;
	let mut v307: bool;
	let mut v310: u32;
	let mut v311: bool;
	let mut v314: bool;
	let mut v426: u32;
	let mut v428: bool;
	let mut v431: bool;
	let mut v308: i32;
	let mut v298: i32;
	let mut v315: i32;
	let mut v299: bool;
	let mut v300: u32;
	let mut v301: bool;
	let mut v341: bool;
	let mut v317: u32;
	let mut v335: bool;
	let mut v318: u64;
	let mut v322: u16;
	let mut v323: u32;
	let mut v325: u64;
	let mut v331: bool;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v336: R<2>;
	let mut v345: u32;
	let mut v362: R<2>;
	let mut v360: bool;
	let mut v348: u32;
	let mut v349: bool;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v352: bool;
	let mut v355: bool;
	let mut v412: u32;
	let mut v370: R<2>;
	let mut v397: u32;
	let mut v382: u64;
	let mut v375: u64;
	let mut v376: u32;
	let mut v383: u64;
	let mut v384: u64;
	let mut v391: u32;
	let mut v395: R<2>;
	let mut v377: u64;
	let mut v378: i64;
	let mut v380: u64;
	let mut v403: u32;
	let mut v406: u32;
	v13 = k;
	v25 = R([vdupq_n_u32(0); 2]);
	v42 = (cx.fp as u64).wrapping_add(512);
	v43 = (cx.fp as u64).wrapping_add(3072);
	ifb27514bbc292a9c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v45 = (cx.fp as u64).wrapping_add(17408);
	core::ptr::copy((v45 as u64) as *const u8, (v43 as u64) as *mut u8, 80);
	core::ptr::copy((v43 as u64) as *const u8, (v42 as u64) as *mut u8, 80);
	v48 = a0.wrapping_add(184u64);
	core::ptr::copy((v42 as u64) as *const u8, (v48 as u64) as *mut u8, 80);
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	v52 = a0.wrapping_add(312u64);
	v53 = (cx.fp as u64).wrapping_add(564);
	v54 = (((v53 as u64)) as *const u32).read_unaligned();
	(((v52 as u64)) as *mut u32).write_unaligned(v54);
	v56 = a0.wrapping_add(324u64);
	v57 = (cx.fp as u64).wrapping_add(556);
	v58 = (((v57 as u64)) as *const u32).read_unaligned();
	(((v56 as u64)) as *mut u32).write_unaligned(v58);
	v60 = a0.wrapping_add(328u64);
	v61 = (cx.fp as u64).wrapping_add(560);
	v62 = (((v61 as u64)) as *const u32).read_unaligned();
	(((v60 as u64)) as *mut u32).write_unaligned(v62);
	v64 = a0.wrapping_add(316u64);
	(((v64 as u64)) as *mut u32).write_unaligned(2u32);
	v66 = (((v61 as u64)) as *const u32).read_unaligned();
	v67 = (((v57 as u64)) as *const u32).read_unaligned();
	if ((v66 == v67)) {
		return ;
	} else {
		v71 = a0.wrapping_add(300u64);
		v72 = (((v71 as u64)) as *const u32).read_unaligned();
		if ((v72 == 0u32)) {
			return ;
		} else {
			v76 = (cx.fp as u64).wrapping_add(576);
			v77 = ((((v76 as u64)) as *const u8).read_unaligned() != 0);
			if v77 {
				'b11: {
					v79 = a0.wrapping_add(280u64);
					v80 = (((v79 as u64)) as *const u64).read_unaligned();
					if ((((((v80.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v89 = (((v42 as u64)) as *const u64).read_unaligned();
						v90 = (((v79 as u64)) as *const u64).read_unaligned();
						v98 = (((v89.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v90.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v101 = v98;
						break 'b11;
					} else {
						v101 = 0u64;
						break 'b11;
					}
				}
				if ((v101 == 0u64)) {
					return ;
				} else {
					v105 = (((v42 as u64)) as *const u64).read_unaligned();
					v107 = (((v105.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v64 as u64)) as *mut u32).write_unaligned(3u32);
					v109 = a0.wrapping_add(344u64);
					v111 = (((v101 as u64)) as u64);
					(((v109 as u64)) as *mut u64).write_unaligned(v111.wrapping_add(4u64.wrapping_mul((((v107 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v120 = (((v42 as u64)) as *const u64).read_unaligned();
					v121 = if54c151f71646278(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, 0u32);
					v134 = (((v120.wrapping_add(((v101.wrapping_add(((4u32.wrapping_mul(((((((((((((v121 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v107))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v56 as u64)) as *mut u32).write_unaligned(v134);
					(((v60 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			} else {
				v86 = i796d487504382c4a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
				if ((!v86)) {
					v138 = (((v56 as u64)) as *const u32).read_unaligned();
					(((v60 as u64)) as *mut u32).write_unaligned(v138);
					return ;
				} else {
					'b16: {
						v141 = (((v71 as u64)) as *const u32).read_unaligned();
						v142 = (0u32 < v141);
						if v142 {
							v152 = (cx.fp as u64).wrapping_add(568);
							v153 = (((v152 as u64)) as *const u32).read_unaligned();
							v154 = (0u32 < v153);
							v157 = v154;
							break 'b16;
						} else {
							v157 = v142;
							break 'b16;
						}
					}
					'b19: {
						if v157 {
							v159 = (cx.fp as u64).wrapping_add(536);
							v160 = (((v159 as u64)) as *const u64).read_unaligned();
							v162 = (((v160.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v163 = (v162 as u32);
							v165 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v169 = (v163 == ((((v165.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v172 = v169;
							break 'b19;
						} else {
							v172 = v157;
							break 'b19;
						}
					}
					'b23: {
						if v172 {
							v144 = 0u32;
							'l22: loop {
								v145 = v144.wrapping_add(1u32);
								v146 = any(&v13);
								if v146 {
									'b32: {
										v176 = (((v71 as u64)) as *const u32).read_unaligned();
										v177 = (v145 < v176);
										if v177 {
											v180 = (cx.fp as u64).wrapping_add(568);
											v181 = (((v180 as u64)) as *const u32).read_unaligned();
											v182 = (v145 < v181);
											v185 = v182;
											break 'b32;
										} else {
											v185 = v177;
											break 'b32;
										}
									}
									'b44: {
										if v185 {
											v187 = (cx.fp as u64).wrapping_add(536);
											v188 = (((v187 as u64)) as *const u64).read_unaligned();
											v191 = (((v188.wrapping_add(((v145 as u64))) as u64)) as *const u8).read_unaligned();
											v192 = (v191 as u32);
											v194 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v200 = (v192 == ((((v194.wrapping_shr(((4u32.wrapping_mul(v145) as u64)) as u32) as u32)) & 15u32)));
											v203 = v200;
											break 'b44;
										} else {
											v203 = v185;
											break 'b44;
										}
									}
									if v203 {
										v144 = v145;
										continue 'l22;
									} else {
										v148 = v145;
										break 'b23;
									}
								} else {
									v148 = v145;
									break 'b23;
								}
							}
						} else {
							v148 = 0u32;
							break 'b23;
						}
					}
					'b31: {
						v149 = (((v71 as u64)) as *const u32).read_unaligned();
						if ((v148 < v149)) {
							(v207, v208) = (0u32, v25);
							'l30: loop {
								'b65: {
									'b41: {
										if ((v207 == 1u32)) {
											v217 = (((v71 as u64)) as *const u32).read_unaligned();
											if ((v217 == 1u32)) {
												v221 = (cx.fp as u64).wrapping_add(544);
												v222 = (((v221 as u64)) as *const u64).read_unaligned();
												if ((v222 != 0u64)) {
													v226 = (cx.fp as u64).wrapping_add(552);
													v227 = (((v226 as u64)) as *const u32).read_unaligned();
													if ((v227 != 2u32)) {
														v231 = (((v221 as u64)) as *const u64).read_unaligned();
														v233 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v237 = i0dec722a2b54c788(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v231, ((((v233.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v237 != 0u64)) {
															v246 = (cx.fp as u64).wrapping_add(6400);
															v247 = if54c151f71646278(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, 0u32);
															v248 = (cx.fp as u64).wrapping_add(6656);
															i584cf4f55cdf8316(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v237, v247);
															v250 = (cx.fp as u64).wrapping_add(10240);
															core::ptr::copy((v250 as u64) as *const u8, (v248 as u64) as *mut u8, 8);
															core::ptr::copy((v248 as u64) as *const u8, (v246 as u64) as *mut u8, 8);
															(((v64 as u64)) as *mut u32).write_unaligned(5u32);
															v254 = a0.wrapping_add(336u64);
															v256 = (v237.wrapping_add(136u64) as i64);
															v257 = (((v221 as u64)) as *const u64).read_unaligned();
															(((v254 as u64)) as *mut u32).write_unaligned(((v256.wrapping_sub(((v257 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v263 = (((v246 as u64)) as *const u32).read_unaligned();
															(((v56 as u64)) as *mut u32).write_unaligned(v263);
															v265 = (cx.fp as u64).wrapping_add(6404);
															v266 = (((v265 as u64)) as *const u32).read_unaligned();
															(((v60 as u64)) as *mut u32).write_unaligned(v266);
															v268 = orr_r(v208, v13);
															v271 = v268;
															break 'b65;
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												} else {
													break 'b41;
												}
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									}
									'b55: {
										v241 = (cx.fp as u64).wrapping_add(8704);
										core::ptr::copy((v42 as u64) as *const u8, (v241 as u64) as *mut u8, 80);
										v243 = (cx.fp as u64).wrapping_add(8768);
										v244 = ((((v243 as u64)) as *const u8).read_unaligned() != 0);
										if v244 {
											v280 = 0u32;
											break 'b55;
										} else {
											v276 = (((v241 as u64)) as *const u64).read_unaligned();
											v278 = (((v276.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v280 = v278;
											break 'b55;
										}
									}
									if ((0u32 < v280)) {
										(v283, v284) = (0u32, v208);
										'l66: loop {
											'b88: {
												v285 = i269a756a8da60cd0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, v42, v283);
												v287 = (((v285.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v289 = (((v285.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v290 = (v207 == 0u32);
												if v290 {
													'b83: {
														v294 = (v289 == 2u32);
														if v294 {
															v303 = (((v71 as u64)) as *const u32).read_unaligned();
															v304 = (v287 >= v303);
															v307 = v304;
															break 'b83;
														} else {
															v307 = v294;
															break 'b83;
														}
													}
													v308 = (v307 as i32);
													v298 = v308;
													break 'b88;
												} else {
													'b84: {
														v296 = (v289 == 0u32);
														if v296 {
															v310 = (((v71 as u64)) as *const u32).read_unaligned();
															v311 = (v287 == v310);
															v314 = v311;
															break 'b84;
														} else {
															v314 = v296;
															break 'b84;
														}
													}
													v315 = (v314 as i32);
													v298 = v315;
													break 'b88;
												}
											}
											'b95: {
												v299 = (v298 != 0);
												v300 = (((v71 as u64)) as *const u32).read_unaligned();
												v301 = (0u32 < v300);
												if v301 {
													v341 = v299;
													break 'b95;
												} else {
													v341 = v301;
													break 'b95;
												}
											}
											'b99: {
												if v341 {
													v317 = 0u32;
													'l98: loop {
														v318 = v285.wrapping_add(8u64);
														v322 = (((v318.wrapping_add(((2u32.wrapping_mul(v317) as u64))) as u64)) as *const u16).read_unaligned();
														v323 = (v322 as u32);
														v325 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v331 = (v323 == ((((v325.wrapping_shr(((4u32.wrapping_mul(v317) as u64)) as u32) as u32)) & 15u32)));
														v332 = bic_r(v13, v284);
														v333 = any(&v332);
														if v333 {
															v345 = v317.wrapping_add(1u32);
															if v333 {
																'b115: {
																	v348 = (((v71 as u64)) as *const u32).read_unaligned();
																	v349 = (v345 < v348);
																	if v349 {
																		v352 = if any(&v332) { v331 } else { v349 };
																		v355 = v352;
																		break 'b115;
																	} else {
																		v355 = v349;
																		break 'b115;
																	}
																}
																if v355 {
																	v317 = v345;
																	continue 'l98;
																} else {
																	v335 = v331;
																	break 'b99;
																}
															} else {
																v335 = v331;
																break 'b99;
															}
														} else {
															v335 = v331;
															break 'b99;
														}
													}
												} else {
													v335 = v299;
													break 'b99;
												}
											}
											'b106: {
												v336 = bic_r(v13, v284);
												if ((!v335)) {
													v362 = v284;
													break 'b106;
												} else {
													v360 = any(&v336);
													if v360 {
														if v290 {
															(((v64 as u64)) as *mut u32).write_unaligned(4u32);
															ib9852c6484d4d9cc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v336, a0, v285);
															v370 = orr_r(v284, v336);
															v362 = v370;
															break 'b106;
														} else {
															if v360 {
																'b128: {
																	if v360 {
																		v397 = (((v71 as u64)) as *const u32).read_unaligned();
																		if ((0u32 < v397)) {
																			(v375, v376) = (2611923443488327891u64, 0u32);
																			'l129: loop {
																				v377 = (((v42 as u64)) as *const u64).read_unaligned();
																				v378 = if54c151f71646278(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v336, a0, v376);
																				v380 = i528cbaef325574fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v336, v377, 0u32, v375, ((v378 as u64)));
																				if v360 {
																					v403 = v376.wrapping_add(1u32);
																					if v360 {
																						v406 = (((v71 as u64)) as *const u32).read_unaligned();
																						if ((v403 < v406)) {
																							(v375, v376) = (v380, v403);
																							continue 'l129;
																						} else {
																							v382 = v380;
																							break 'b128;
																						}
																					} else {
																						v382 = v380;
																						break 'b128;
																					}
																				} else {
																					v382 = v380;
																					break 'b128;
																				}
																			}
																		} else {
																			v382 = 2611923443488327891u64;
																			break 'b128;
																		}
																	} else {
																		v382 = 2611923443488327891u64;
																		break 'b128;
																	}
																}
																v383 = (((v42 as u64)) as *const u64).read_unaligned();
																v384 = ib8642ba9eef6514f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v336, v383, 0u32, v283, v382);
																(((v64 as u64)) as *mut u32).write_unaligned(1u32);
																(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v283);
																(((v56 as u64)) as *mut u32).write_unaligned(((v384.wrapping_shr(32u64 as u32) as u32)));
																v391 = (((v56 as u64)) as *const u32).read_unaligned();
																(((v60 as u64)) as *mut u32).write_unaligned(v391.wrapping_add(((v384 as u32))));
																v395 = orr_r(v284, v336);
																v362 = v395;
																break 'b106;
															} else {
																v362 = v284;
																break 'b106;
															}
														}
													} else {
														v362 = v284;
														break 'b106;
													}
												}
											}
											v363 = bic_r(v13, v362);
											v364 = any(&v363);
											if v364 {
												v412 = v283.wrapping_add(1u32);
												if v364 {
													if ((v412 < v280)) {
														(v283, v284) = (v412, v362);
														continue 'l66;
													} else {
														v271 = v362;
														break 'b65;
													}
												} else {
													v271 = v362;
													break 'b65;
												}
											} else {
												v271 = v362;
												break 'b65;
											}
										}
									} else {
										v271 = v208;
										break 'b65;
									}
								}
								v272 = bic_r(v13, v271);
								v273 = any(&v272);
								if v273 {
									v420 = v207.wrapping_add(1u32);
									if v273 {
										'b87: {
											v423 = (v420 < 2u32);
											if v423 {
												v426 = (((v71 as u64)) as *const u32).read_unaligned();
												v428 = if any(&v272) { ((v148 < v426)) } else { v423 };
												v431 = v428;
												break 'b87;
											} else {
												v431 = v423;
												break 'b87;
											}
										}
										if v431 {
											(v207, v208) = (v420, v271);
											continue 'l30;
										} else {
											v211 = v271;
											break 'b31;
										}
									} else {
										v211 = v271;
										break 'b31;
									}
								} else {
									v211 = v271;
									break 'b31;
								}
							}
						} else {
							v211 = v25;
							break 'b31;
						}
					}
					v212 = bic_r(v13, v211);
					v213 = any(&v212);
					if v213 {
						if ((v148 == 0u32)) {
							return ;
						} else {
							if v213 {
								'b64: {
									v440 = (((v57 as u64)) as *const u32).read_unaligned();
									v441 = (((v61 as u64)) as *const u32).read_unaligned();
									if v213 {
										if ((v440 < v441)) {
											(v444, v445) = (v440, v441);
											'l67: loop {
												'b80: {
													v447 = v444.wrapping_add(v445).checked_div(2u32).unwrap_or(0);
													v448 = if2d3b68b269253f1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v212, a0, v42, v447, v148);
													if ((v448 < (0i64 as i32))) {
														v462 = v447.wrapping_add(1u32);
														(v465, v466) = (v462, v445);
														break 'b80;
													} else {
														(v465, v466) = (v444, v447);
														break 'b80;
													}
												}
												if v213 {
													if ((v465 < v466)) {
														(v444, v445) = (v465, v466);
														continue 'l67;
													} else {
														v451 = v465;
														break 'b64;
													}
												} else {
													v451 = v465;
													break 'b64;
												}
											}
										} else {
											v451 = v440;
											break 'b64;
										}
									} else {
										v451 = v440;
										break 'b64;
									}
								}
								(((v64 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v148);
								(((v56 as u64)) as *mut u32).write_unaligned(v451);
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

/// `layer_part`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0cef4f17f618b1fd(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	v1 = k;
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = i803aa747e981cb81(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v10);
	(v15, v16, v17) = (v1, splat(v12 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v26 = clt_r(v16, v17);
				v27 = and_r(v15, v26);
				v28 = any(&v27);
				if v28 {
					v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v16, v17).0[r], vdupq_n_s32(-1))));
					v33 = i397b1db4d8437467(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v27, v10, 0u32, v32, 0u32, 0u64);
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
				v44 = i397b1db4d8437467(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, v10, 0u32, v16, 0u32, 0u64);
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

/// `merge_encwords_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d3158b817c08971(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			if8563c48286bdd7d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i78d9941430597ae6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			idafd1c53f6196484(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i331ecc5299a347de(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, splat64(v125 as u64), v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d36f5aaa5acb88e(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = (*cx.argv.add(1) as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = ((*cx.argv.add(3) as *const usize).read_unaligned() as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i5d44b02ef2f5e81c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v61);
	return;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d96559c297e3ef0(cx: Cx, k: R<2>, a0: R<2>, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v19: R<2>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `packed_perm`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0dec722a2b54c788(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v9, v13);
			'l3: loop {
				'b7: {
					v34 = v24.wrapping_add(((v29.wrapping_mul(200u32) as u64)));
					v36 = (((v34.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v36 == a1)) {
						v46 = orr_r(v30, v5);
						(v49, v50) = (v46, v34);
						break 'b7;
					} else {
						(v49, v50) = (v30, v31);
						break 'b7;
					}
				}
				v51 = bic_r(v5, v49);
				v52 = any(&v51);
				if v52 {
					v54 = v29.wrapping_add(1u32);
					if v52 {
						if ((v54 < v26)) {
							(v29, v30, v31) = (v54, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v9, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v5, v39);
	return (if any(&v41) { 0u64 } else { v40 });
}

/// `packed_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e39264f8bd12528(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = idd35c0d974ecc5dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `cand_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e8452dd14010265(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b3: {
		v2 = k;
		v10 = 0u32;
		v16 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v18 = clt_r(a4, v16);
		v19 = and_r(v2, v18);
		v20 = bic_r(v2, v18);
		v21 = any(&v19);
		if v21 {
			v23 = ia3ac78f4dd926cfc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v19, a0, a1, a4);
			v26 = v23;
			break 'b3;
		} else {
			v26 = splat(v10 as u32);
			break 'b3;
		}
	}
	'b8: {
		v27 = bsl_r(v20, splat(4294967295u32 as u32), v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = i773d1c0caa16745f(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v30, a0, a2, a3, true, v27, a5);
				v34 = v33;
				v35 = and_r(v30, v34);
				v36 = bic_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v42 = i773d1c0caa16745f(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v36, a0, a2, a3, false, v27, a5);
					v43 = v42;
					v44 = bic_r(v36, v43);
					v46 = bsl_r(v36, bsl_r(v44, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
					v49 = v46;
					break 'b9;
				} else {
					v49 = splat((1i64 as i32) as u32);
					break 'b9;
				}
			}
			v50 = bsl_r(v30, v49, splat((0i64 as i32) as u32));
			v40 = v50;
			break 'b8;
		} else {
			v40 = splat((0i64 as i32) as u32);
			break 'b8;
		}
	}
	return v40;
}

/// `claim`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0ea8af255f7529e4(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = ic2f5eafc92fb50b9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0ebb812a2adb5fe1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v60: u64;
	let mut v69: u64;
	let mut v79: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v83: u32;
	let mut v84: u64;
	let mut v88: u32;
	let mut v95: u64;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v133: i32;
	let mut v134: u32;
	let mut v135: bool;
	let mut v120: u32;
	let mut v140: u32;
	let mut v121: bool;
	let mut v154: u32;
	let mut v157: u64;
	let mut v144: u32;
	let mut v145: bool;
	'b3: {
		v4 = k;
		v21 = (a3 as u64);
		v23 = (((a2 & 63u32)) as u64);
		v26 = (v21.wrapping_shr(v23 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v28 = 63u32.wrapping_sub(((v26 as u32)));
		v34 = v21.wrapping_sub(1u64.wrapping_shl(((((v28 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v23 as u32));
		v35 = a2.wrapping_add(v28);
		v36 = (18446744073709551614u64 as u32);
		v37 = v35.wrapping_add(v36);
		v38 = (v37 & 63u32);
		v41 = (v34.wrapping_shr(((v38 as u64)) as u32) as u32);
		v43 = v28.wrapping_shl(2u32 as u32).wrapping_add(v41);
		if ((v38 < 32u32)) {
			v47 = 1u32.wrapping_shl(((v37 & 31u32)) as u32);
			v50 = v47;
			break 'b3;
		} else {
			v50 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v52 = v50.wrapping_add(((18446744073709551615u64 as u32)));
		v54 = (((v34 as u32)) & v52);
		v60 = (((a0.wrapping_add(((a1.wrapping_add(v43.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v60 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v69 = i9ce71603fb7c3757(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1.wrapping_add(((((v60 as u32)) & v36))), v54);
			v79 = v69;
			break 'b6;
		} else {
			v73 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
			v74 = i76f7d17ef318463d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, a1, a2, a3);
			if ((((((v73 == 4u32)) as i32)) != (0i64 as i32))) {
				v83 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u32).read_unaligned();
				v84 = (v83 as u64);
				v88 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((((((v88 == 0u32)) as i32)) != (0i64 as i32))) {
					v79 = v84;
					break 'b6;
				} else {
					if ((((((v88 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
						v104 = (((v83 as i32)) as u64);
						v79 = v104;
						break 'b6;
					} else {
						v109 = a1.wrapping_add((((((v88 as i32)) as u32)).wrapping_shl(3u32 as u32)));
						v112 = (((a0.wrapping_add(((v109 as u64))) as u64)) as *const u32).read_unaligned();
						(v114, v115) = (0u32, v112);
						'l13: loop {
							'b18: {
								if ((((((v114 < v115)) as i32)) != (0i64 as i32))) {
									'b19: {
										v125 = v114.wrapping_add(v115.wrapping_sub(v114).wrapping_shr(1u32 as u32));
										v131 = (((a0.wrapping_add(((v109.wrapping_add(v125.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v133 = (((v131 <= a3)) as i32);
										v134 = v125.wrapping_add(1u32);
										v135 = (v133 != (0i64 as i32));
										if v135 {
											v140 = v134;
											break 'b19;
										} else {
											v140 = v114;
											break 'b19;
										}
									}
									'b24: {
										if v135 {
											v144 = v115;
											break 'b24;
										} else {
											v144 = v125;
											break 'b24;
										}
									}
									v145 = any(&v4);
									if v145 {
										(v114, v115) = (v140, v144);
										continue 'l13;
									} else {
										v120 = 0u32;
										break 'b18;
									}
								} else {
									v120 = v114;
									break 'b18;
								}
							}
							v121 = any(&v4);
							if v121 {
								v154 = (((a0.wrapping_add(((v109.wrapping_add(v120.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v157 = ((((v154 as u64)).wrapping_shl(32u64 as u32)) | v84);
								v79 = v157;
								break 'b6;
							} else {
								v79 = 0u64;
								break 'b6;
							}
						}
					}
				}
			} else {
				v95 = (((a0.wrapping_add(((v74 as u64))) as u64)) as *const u64).read_unaligned();
				v79 = v95;
				break 'b6;
			}
		}
	}
	return v79;
}

