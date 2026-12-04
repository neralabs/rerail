//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_sort`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e1dec98edf79250(cx: Cx) {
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
	i54087260aff9b212(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e3e93798be82977(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v208: u64;
	v5 = k;
	v42 = (l64(a3)[first(&v5)] as u64);
	v44 = eq64(a3, splat64(v42 as u64));
	v45 = bic_r(v5, v44);
	v46 = any(&v45);
	if v46 {
		v48 = (cx.fp as u64 + 7936);
		v49 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v51 = (cx.fp as u64 + 73216);
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
		{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
		v54 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v5, v56);
		v58 = bic_r(v5, v57);
		v59 = any(&v58);
		if v59 {
			'b7: {
				v63 = (words1(v54)[first(&v58)] as u32);
				v64 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v58, a5, a3, v63);
				v66 = lda_u32(add64(a3, splat64(12u64 as u64)), v58);
				v71 = bsl_w(v58, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v54, v66), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v73 = lda_u32(add64(a3, splat64(16u64 as u64)), v58);
				v77 = bsl_w(v58, add64(splat64(a2 as u64), cat_w(mul_r(v54, v73), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v83 = mul64(cat_w(mul_r(v54, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v85 = bsl_w(v58, add64(splat64(a4 as u64), v83), splat64(a4 as u64));
				v87 = bsl_w(v58, add64(splat64(a5 as u64), v83), splat64(a5 as u64));
				v90 = add_r(mul_r(sub_r(splat(a27 as u32), v64), splat(16u32 as u32)), a28);
				v91 = lda_u32(a3, v58);
				v96 = lda_u32(add64(v85, mul64(cat_w(add_r(splat(0u32 as u32), v91), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
				v97 = cge_r(v90, v96);
				v98 = v97;
				v99 = bic_r(v58, v98);
				v100 = any(&v99);
				if v100 {
					v104 = lda_u32(add64(v87, splat64(360u64 as u64)), v99);
					v105 = cne_r(v104, splat(0u32 as u32));
					v106 = v105;
					v107 = bic_r(v99, v106);
					v109 = lda_u32(add64(v87, splat64(364u64 as u64)), v107);
					v112 = bsl_r(v99, orr_r(v105, cne_r(v109, splat(0u32 as u32))), v97);
					v115 = v112;
					break 'b7;
				} else {
					v115 = v97;
					break 'b7;
				}
			}
			v116 = v115;
			v117 = and_r(v58, v116);
			v118 = orr_r(v57, v117);
			v119 = bic_r(v58, v118);
			v120 = any(&v119);
			if v120 {
				'b12: {
					v122 = fla(cx.fp as u64 + 19968, 208);
					v123 = fla(cx.fp as u64 + 26624, 208);
					v124 = (l64(v71)[first(&v119)] as u64);
					v125 = (l64(v77)[first(&v119)] as u64);
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v124, v125, true);
					v127 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v119, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v119, 208);
					v130 = fla(cx.fp as u64 + 33280, 64);
					v131 = add64(v71, splat64(4u64 as u64));
					v132 = lda_u32(v131, v119);
					v133 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v132);
					v134 = fla(cx.fp as u64 + 20172, 208);
					v135 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v136 = fla(cx.fp as u64 + 35328, 64);
					v137 = (l64(v133)[first(&v119)] as u64);
					v139 = eq64(v133, splat64(v137 as u64));
					v140 = bic_r(v119, v139);
					v141 = any(&v140);
					if v141 {
						i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v133, v135);
						v145 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					} else {
						i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v137, v135);
						v149 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v119, 64);
						break 'b12;
					}
				}
				'b15: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v119, 64);
					v153 = lda_u32(v131, v119);
					v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v153);
					v155 = fla(cx.fp as u64 + 37632, 104);
					v157 = lda_u32(add64(v71, splat64(12u64 as u64)), v119);
					v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v48, v157);
					v159 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v119, 64);
					v161 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v163 = lda_u32(add64(v161, splat64(4u64 as u64)), v119);
					v164 = fla(cx.fp as u64 + 40960, 104);
					v165 = (l64(v158)[first(&v119)] as u64);
					v167 = eq64(v158, splat64(v165 as u64));
					v168 = bic_r(v119, v167);
					v169 = (l64(v122)[first(&v119)] as u64);
					v171 = eq64(v122, splat64(v169 as u64));
					v172 = bic_r(v119, v171);
					v173 = orr_r(v168, v172);
					v174 = any(&v173);
					if v174 {
						ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v158, v122, v163);
						v177 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					} else {
						i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v165, v169, v163);
						v181 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v119, 104);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v119, 104);
					v185 = fla(cx.fp as u64 + 44288, 352);
					v186 = (l64(v130)[first(&v119)] as u64);
					v188 = eq64(v130, splat64(v186 as u64));
					v189 = bic_r(v119, v188);
					v190 = orr_r(v172, v189);
					v191 = (l64(v154)[first(&v119)] as u64);
					v193 = eq64(v154, splat64(v191 as u64));
					v194 = bic_r(v119, v193);
					v195 = orr_r(v190, v194);
					v196 = (l64(v155)[first(&v119)] as u64);
					v198 = eq64(v155, splat64(v196 as u64));
					v199 = bic_r(v119, v198);
					v200 = orr_r(v195, v199);
					v201 = any(&v200);
					if v201 {
						iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v122, v130, v154, v155);
						v204 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v119, 352);
						break 'b18;
					} else {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v169, v186, v191, v196);
						v208 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v208 as u64); 16], &v119, 352);
						break 'b18;
					}
				}
				i9962c9f5801e10d3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v119, v185, v90);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i5e72e60a78b8098e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v42, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e78a37aaf8f8fc9(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = if2065f961cc2fef9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zrob((cx.fp as u64 + 1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i365b76884b355c70(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i365b76884b355c70(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i365b76884b355c70(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 1280), &v2, 8);
	return ;
}

/// `text_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e7a1041239998f9(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<1>;
	v0 = k;
	v4 = 0u32;
	v7 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v8 = fla(cx.fp as u64 + 768, 4);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64 + 768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v11, v12, v13) = (v0, splat(v4 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla(cx.fp as u64 + 1024, 4);
			v17 = i87a7dadd9fd9ab85(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v11, splat64(a0 as u64), v8, v16);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `wv_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e7d79eab7a3b002(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) {
	let mut v2: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<1>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v66: R<1>;
	let mut v57: u32;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v80: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words1(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words1(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words1(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1e92d830a1115c11(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1eb9287cd10a8a5d(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i77ed21f06d444efd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `runs_claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1efeef4987e0a7c6(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v3 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v9 = (l64(a0)[first(&v3)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v16 = lda_u32(add64(a0, splat64(332u64 as u64)), v3);
				v18 = { let a = l64(add64(a0, splat64(336u64 as u64))); let xs = words1(splat(a1 as u32)); let ys = [0; 16]; let b = bits(&v3); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v19 = add_r(v18, splat(a1 as u32));
				v21 = cgt_r(v19, v16);
				v22 = and_r(v3, v21);
				v23 = any(&v22);
				if v23 {
					v29 = add64(a0, splat64(340u64 as u64));
					v31 = cgt_r(v18, v16);
					v32 = bic_r(v22, v31);
					{ let a = l64(v29); let xs = words1(sub_r(v19, bsl_r(v32, v16, v18))); let ys = [0; 16]; let b = bits(&v22); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					(v38, v39) = (v22, 4294967295u32);
					break 'b6;
				} else {
					(v38, v39) = (v6, v7);
					break 'b6;
				}
			}
			v40 = bic_r(v3, v38);
			v41 = bsl_r(v40, v18, splat(v39 as u32));
			v27 = v41;
			break 'b5;
		} else {
			v25 = i43308f4bea9f4f93(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f55e8f695474e22(cx: Cx) {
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
	ic7475292a0b72b96(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f66893b86392c49(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v3, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
				v63 = (((v42 as u64)) as *const u32).read_unaligned();
				v64 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v63 as u32));
				v65 = fla(cx.fp as u64 + 25088, 104);
				v67 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v68 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v67 as u32));
				v69 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
				v71 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v73 = lda_u32(add64(v71, splat64(4u64 as u64)), v3);
				v74 = fla(cx.fp as u64 + 28416, 104);
				v75 = (l64(v68)[first(&v3)] as u64);
				v77 = eq64(v68, splat64(v75 as u64));
				v78 = bic_r(v3, v77);
				v79 = (l64(v24)[first(&v3)] as u64);
				v81 = eq64(v24, splat64(v79 as u64));
				v82 = bic_r(v3, v81);
				v83 = orr_r(v78, v82);
				v84 = any(&v83);
				if v84 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v68, v24, v73);
					v87 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v75, v79, v73);
					v91 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v3, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v3, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v3, 64);
			v96 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v98 = lda_u32(add64(v96, splat64(8u64 as u64)), v3);
			v100 = cne_r(v98, splat(0u32 as u32));
			v101 = bic_r(v3, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla(cx.fp as u64 + 25168, 104);
				v105 = ld_u32(((cx.fp as u64 + 25168)) as *const u8, iota(0), 104);
				v106 = fla(cx.fp as u64 + 25176, 104);
				v107 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
				v109 = cgt_r(v107, splat(1u32 as u32));
				v110 = and_r(v101, v109);
				v111 = bic_r(v101, v109);
				v112 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
				v115 = bsl_r(v101, mul_r(v105, bsl_r(v111, splat(1u32 as u32), v112)), splat(0u32 as u32));
				v30 = v115;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i9266278b87ef994d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f76dbcb08479fd8(cx: Cx) {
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
	i048f0e1eddfe5837(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_crows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f78e07c8ea099b8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1f8748cd46ab0e47(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v31 = lda_u32(add64(v27, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v36 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v37 = and_r(v1, v36);
			v38 = bic_r(v1, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v45 = add64(a0, splat64(184u64 as u64));
					v46 = lda_u64(v45, v38);
					v47 = (a4 > (0i64 as i32));
					if v47 {
						v52 = 3u32;
						break 'b8;
					} else {
						v52 = 2u32;
						break 'b8;
					}
				}
				'b11: {
					v53 = mul_r(splat(8u32 as u32), a2);
					v59 = lda_u32(add64(v46, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v52 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
					v60 = lda_u64(v45, v38);
					if v47 {
						v64 = 2u32;
						break 'b11;
					} else {
						v64 = 3u32;
						break 'b11;
					}
				}
				'b14: {
					v70 = lda_u32(add64(v60, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v64 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
					v71 = ic2168281f2fdf5c2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v38, a0, a1, a2, v59, a3, v70);
					v72 = ceq_r(v71, splat(4294967295u32 as u32));
					v73 = v72;
					v74 = and_r(v38, v73);
					v75 = any(&v74);
					if v75 {
						v77 = ic2168281f2fdf5c2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a0, a1, a2, v59, a3, v59);
						v79 = bsl_r(v74, ceq_r(v77, a3), v72);
						v82 = v79;
						break 'b14;
					} else {
						v82 = v72;
						break 'b14;
					}
				}
				v83 = bsl_r(v38, v82, splat(if true { u32::MAX } else { 0 }));
				v43 = v83;
				break 'b5;
			} else {
				v43 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v41 = i106c06380f60f418(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1, a2, a3, a4);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fa64e76d1457fbf(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = ib2a99906e3321c8b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fcf6e40e7fdb46c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1)] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
				v32 = ceq_r(v31, splat(4294967295u32 as u32));
				v33 = v32;
				v34 = bic_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					v42 = lda_u32(add64(a2, splat64(324u64 as u64)), v34);
					v49 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v42, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v34);
					v50 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v49, splat(a4 as u32));
					v54 = lda_u32(add64(a0, cat_w(add_r(v50, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
					v58 = bsl_r(v34, ceq_r(cne_r(and_r(v54, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v32);
					v61 = v58;
					break 'b6;
				} else {
					v61 = v32;
					break 'b6;
				}
			}
			v62 = v61;
			v63 = and_r(v1, v62);
			v64 = bic_r(v1, v63);
			v65 = any(&v64);
			if v65 {
				v73 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v31), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v64);
				v74 = bsl_r(v64, v73, splat(4294967295u32 as u32));
				v39 = v74;
				break 'b5;
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = ia2a3600b5cd87b57(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1fd4be1220b3c1f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i788214befe6fab1b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20094d5bf08e5d3e(cx: Cx, k: R<1>, a0: R<2>, a1: u32) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v20: u64;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v47: R<2>;
	let mut v51: u64;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v75: u64;
	let mut v78: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = fla(cx.fp as u64 + 3072, 248);
		v8 = fla(cx.fp as u64 + 11008, 248);
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			i8857f90010ee9bd1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
			v16 = fla(cx.fp as u64 + 40960, 248);
			cpyb((cx.fp as u64 + 11008), (cx.fp as u64 + 40960), &v1, 248);
			break 'b3;
		} else {
			i804ec506e80ebb59(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, 32u32);
			v20 = (cx.fp as u64 + 40960);
			cpy(at((cx.fp as u64 + 11008), iota(0), 248), [(v20 as u64); 16], &v1, 248);
			break 'b3;
		}
	}
	'b8: {
		cpyb((cx.fp as u64 + 3072), (cx.fp as u64 + 11008), &v1, 248);
		v24 = i1898abbde9055c6e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7);
		v25 = ge64(v24, splat64(2u64 as u64));
		v29 = and_r(v25, ge64(v24, splat64(((a1 as u64)) as u64)));
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = fla(cx.fp as u64 + 19200, 64);
				v34 = fla(cx.fp as u64 + 21248, 64);
				v35 = (l64(v7)[first(&v30)] as u64);
				v37 = eq64(v7, splat64(v35 as u64));
				v38 = bic_r(v30, v37);
				v39 = any(&v38);
				if v39 {
					i90898ce75ae52262(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v7, a1);
					v47 = fla(cx.fp as u64 + 38912, 64);
					cpyb((cx.fp as u64 + 21248), (cx.fp as u64 + 38912), &v30, 64);
					break 'b9;
				} else {
					i6d6f7127f72f9f52(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v30, v35, a1);
					v51 = (cx.fp as u64 + 38912);
					cpy(at((cx.fp as u64 + 21248), iota(0), 64), [(v51 as u64); 16], &v30, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 21248), &v30, 64);
			v55 = ld_u32(((cx.fp as u64 + 19200)) as *const u8, iota(0), 64);
			v57 = ceq_r(v55, splat(5u32 as u32));
			v58 = and_r(v30, v57);
			v59 = fla(cx.fp as u64 + 23552, 64);
			cpyb((cx.fp as u64 + 23552), (cx.fp as u64 + 19200), &v58, 64);
			v42 = v58;
			break 'b8;
		} else {
			v42 = v5;
			break 'b8;
		}
	}
	v43 = bic_r(v1, v42);
	v44 = any(&v43);
	if v44 {
		'b14: {
			v62 = fla(cx.fp as u64 + 19200, 64);
			v63 = (l64(v7)[first(&v43)] as u64);
			v65 = eq64(v7, splat64(v63 as u64));
			v66 = bic_r(v43, v65);
			v67 = any(&v66);
			if v67 {
				i463b081a21586ce7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v7);
				v71 = fla(cx.fp as u64 + 38400, 64);
				cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 38400), &v43, 64);
				break 'b14;
			} else {
				i86306036333b8cc4(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v43, v63);
				v75 = (cx.fp as u64 + 38400);
				cpy(at((cx.fp as u64 + 19200), iota(0), 64), [(v75 as u64); 16], &v43, 64);
				break 'b14;
			}
		}
		v78 = fla(cx.fp as u64 + 23552, 64);
		cpyb((cx.fp as u64 + 23552), (cx.fp as u64 + 19200), &v43, 64);
		return ;
	} else {
		return ;
	}
}

/// `key_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2015d8fddc062cf6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(v20, a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v20), R([vdupq_n_u32(0); 1]))), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 1]));
						v39 = bsl_w(v26, orr_r(v21, shlv64(v34, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v20), R([vdupq_n_u32(0); 1]))), splat(63)))), v21);
						if v27 {
							v43 = bsl_r(v26, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21) = (v26, v43, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = ibb9bd657ad9d6f03(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i202aac06a4131702(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v58: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v128: u64;
	let mut v133: u32;
	let mut v134: bool;
	let mut v148: R<1>;
	let mut v145: u32;
	let mut v146: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v149: bool;
	let mut v157: R<1>;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v169: u64;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	let mut v194: u32;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: u32;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v165: u32;
	let mut v159: i32;
	let mut v161: R<1>;
	let mut v206: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v208: R<1>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v233: R<1>;
	let mut v236: u32;
	let mut v243: u32;
	let mut v238: u32;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v282: u64;
	let mut v283: R<1>;
	let mut v252: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v289: u32;
	let mut v291: R<1>;
	let mut v292: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v257: bool;
	let mut v311: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v279: R<1>;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v337: R<1>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: u32;
	let mut v344: R<2>;
	let mut v348: R<1>;
	let mut v349: u32;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v420: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v382: R<2>;
	let mut v423: R<1>;
	let mut v424: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v387: u32;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v591: u32;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v596: R<2>;
	let mut v454: u32;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v598: u32;
	let mut v599: R<2>;
	let mut v611: R<2>;
	let mut v601: R<1>;
	let mut v602: u32;
	let mut v603: R<1>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v650: R<1>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v660: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v615: u32;
	let mut v623: u32;
	let mut v661: R<2>;
	let mut v662: R<1>;
	let mut v663: u32;
	let mut v665: u32;
	let mut v497: R<1>;
	let mut v498: u32;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v624: u32;
	let mut v625: R<2>;
	let mut v629: u64;
	let mut v630: R<1>;
	let mut v668: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v572: u32;
	let mut v547: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v556: R<2>;
	let mut v560: u32;
	let mut v640: u32;
	let mut v536: u32;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v563: u32;
	let mut v564: u32;
	let mut v567: u64;
	let mut v568: u32;
	let mut v570: u32;
	let mut v583: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 272);
		v45 = 0u32;
		v58 = 0i64;
		v60 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v95 = iota(cx.lid0);
	v96 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v97 = (cx.fp as u64 + 16896);
	v98 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v100 = (cx.fp as u64 + 55296);
	{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v98 as u64) as *mut u8, 176); }
	{ let f = [(v98 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v97 as u64) as *mut u8, 176); }
	v103 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v15, v13, v94);
	if ((v103 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v107 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v15, v13, v103);
			v111 = v11.wrapping_add((((v103.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v114 = v12.wrapping_add(((v103.wrapping_mul(v62) as u64)));
			v120 = ((v103.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v121 = v14.wrapping_add(v120);
			v122 = v15.wrapping_add(v120);
			v123 = v94.wrapping_sub(v107);
			v125 = ceq_r(v95, splat(0u32 as u32));
			v126 = any(&v125);
			if v126 {
				'b17: {
					v128 = v43.wrapping_add(0u64);
					v133 = (((v121.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v134 = (v123 >= v133);
					if v134 {
						v148 = splat(if v134 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v145 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v146 = (v145 != 0u32);
							if v146 {
								v157 = splat(if v146 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v153 = (((v122.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v125, splat(if ((v153 != 0u32)) { u32::MAX } else { 0 }), splat(if v146 { u32::MAX } else { 0 }));
								v157 = v155;
								break 'b24;
							}
						}
						v159 = (words1(and_r(v157, splat(1)))[first(&v125)] as i32);
						v161 = bsl_r(v125, splat(if ((v159 != 0)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v148 = v161;
						break 'b17;
					}
				}
				'b26: {
					v149 = (words1(v148)[first(&v125)] != 0);
					if v149 {
						v165 = 1u32;
						break 'b26;
					} else {
						v165 = 0u32;
						break 'b26;
					}
				}
				(((v128 as u64)) as *mut u32).write_unaligned(v165);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v139 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v140 = (v139 != 0u32);
		if v140 {
			return;
		} else {
			v169 = (cx.fp as u64 + 29184);
			{ let f = [(v114 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v169 as u64) as *mut u8, 144); }
			v171 = (cx.fp as u64 + 38656);
			{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v171 as u64) as *mut u8, 176); }
			v174 = (((v111.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v9, v171, v174);
			v176 = (((v114 as u64)) as *const u64).read_unaligned();
			v178 = v175.wrapping_add(((v176 as u64)));
			v180 = (((v111.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v97, v180);
			v183 = (((v111.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v184 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v97, v183);
			v186 = (((v178.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v188 = (((v178.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v190 = splat(if ((v186 < v188)) { u32::MAX } else { 0 });
			v191 = bic_r(v9, v190);
			v192 = if any(&v191) { v188 } else { v186 };
			v194 = (((v184.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v196 = (((v184.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v198 = splat(if ((v194 < v196)) { u32::MAX } else { 0 });
			v199 = bic_r(v9, v198);
			v200 = if any(&v199) { v196 } else { v194 };
			(v202, v203, v204, v205) = (v9, v95, splat(v45 as u32), splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v206 = any(&v202);
					if v206 {
						v215 = clt_r(v203, splat(v192 as u32));
						v216 = and_r(v202, v215);
						v217 = any(&v216);
						if v217 {
							v220 = (cx.fp as u64 + 29192);
							v221 = (((v220 as u64)) as *const u32).read_unaligned();
							v222 = i6c605f8265a941f4(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v216, splat64(v97 as u64), splat64(v181 as u64), splat64(v184 as u64), splat(v200 as u32), v221, v203);
							v223 = v222;
							v224 = and_r(v216, v223);
							v225 = bic_r(v216, v223);
							v227 = bsl_r(v225, splat(0u32 as u32), bsl_r(v224, splat(1u32 as u32), v204));
							v229 = bsl_r(v216, add_r(v205, v227), v205);
							if v217 {
								v233 = bsl_r(v216, add_r(v203, splat(v96 as u32)), v203);
								(v202, v203, v204, v205) = (v216, v233, v227, v229);
								continue 'l25;
							} else {
								v208 = v229;
								break 'b31;
							}
						} else {
							v208 = v205;
							break 'b31;
						}
					} else {
						v208 = v205;
						break 'b31;
					}
				}
				'b36: {
					v209 = and_r(v95, splat(15));
					v210 = R(core::array::from_fn(|r| vshlq_u32(v95.0[r], vdupq_n_s32(-4))));
					v211 = v96.checked_div(16u32).unwrap_or(0);
					if ((v211 <= 1u32)) {
						v236 = { let v = words1(v208); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v243 = v236;
						break 'b36;
					} else {
						'b41: {
							v238 = { let v = words1(v208); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v240 = ceq_r(v209, splat(0u32 as u32));
							v241 = any(&v240);
							if v241 {
								{ let i = words1(v210); stj_u32(v240, splat(v238 as u32), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v252 = fla(cx.fp as u64 + 40448, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 40448)) as *mut u32).add(16 * r), v.0[r]); } }
						(v255, v256) = (v9, v209);
						'l43: loop {
							'b51: {
								v257 = any(&v255);
								if v257 {
									v264 = clt_r(v256, splat(v211 as u32));
									v265 = and_r(v255, v264);
									v266 = any(&v265);
									if v266 {
										v272 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v265, v256), 4);
										v273 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stj_u32(v265, add_r(v273, v272), |j| (((cx.fp as u64 + 40448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v266 {
											v279 = bsl_r(v265, add_r(v256, splat(16u32 as u32)), v256);
											(v255, v256) = (v265, v279);
											continue 'l43;
										} else {
											break 'b51;
										}
									} else {
										break 'b51;
									}
								} else {
									break 'b51;
								}
							}
							v259 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
							v260 = { let v = words1(v259); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v243 = v260;
							break 'b36;
						}
					}
				}
				'b42: {
					if v126 {
						v282 = v44.wrapping_add(0u64);
						v283 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v125, splat64(v184 as u64), v243);
						(((v282 as u64)) as *mut u32).write_unaligned((words1(v283)[last(&v125)] as u32));
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v289 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310) = (v9, 0u32, splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), splat(v45 as u32), 0u32, splat64(v58 as u64), splat(v45 as u32));
				'l44: loop {
					v311 = any(&v291);
					if v311 {
						v314 = splat(if ((v292 < v192)) { u32::MAX } else { 0 });
						v315 = and_r(v291, v314);
						v316 = any(&v315);
						if v316 {
							'b58: {
								v319 = add_r(splat(v292 as u32), v95);
								v320 = clt_r(v319, splat(v192 as u32));
								v321 = v320;
								v322 = and_r(v315, v321);
								v323 = any(&v322);
								if v323 {
									v326 = (cx.fp as u64 + 29192);
									v327 = (((v326 as u64)) as *const u32).read_unaligned();
									v328 = i6c605f8265a941f4(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v322, splat64(v97 as u64), splat64(v181 as u64), splat64(v184 as u64), splat(v200 as u32), v327, v319);
									v329 = bsl_r(v322, v328, v320);
									v332 = v329;
									break 'b58;
								} else {
									v332 = v320;
									break 'b58;
								}
							}
							'b69: {
								v333 = v332;
								v334 = and_r(v315, v333);
								v335 = bic_r(v315, v333);
								v337 = bsl_r(v335, splat(0u32 as u32), bsl_r(v334, splat(1u32 as u32), v293));
								v338 = fla(cx.fp as u64 + 36608, 8);
								v339 = and_r(v95, splat(15));
								v340 = R(core::array::from_fn(|r| vshlq_u32(v95.0[r], vdupq_n_s32(-4))));
								v341 = v96.checked_div(16u32).unwrap_or(0);
								if ((v341 <= 1u32)) {
									'b66: {
										v344 = fla(cx.fp as u64 + 40448, 4);
										{ let i = words1(iota(0)); stj_u32(v315, splat(0u32 as u32), |j| (((cx.fp as u64 + 40448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v316 {
											(v348, v349, v350, v351) = (v337, 1u32, v294, v295);
											'l65: loop {
												v352 = { let v = words1(v348); let l = words1(splat(v349 as u32)); let b = bits(&v315); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v353 = iota(cx.lid0 % 32);
												v355 = cge_r(v353, splat(v349 as u32));
												v356 = and_r(v315, v355);
												v357 = bic_r(v315, v355);
												v359 = bsl_r(v357, v348, bsl_r(v356, v352, v350));
												v360 = bsl_r(v315, v359, v351);
												v362 = cge_r(v339, splat(v349 as u32));
												v363 = and_r(v315, v362);
												v365 = bsl_r(v363, add_r(v348, v360), v348);
												if v316 {
													v387 = v349.wrapping_shl(1u32 as u32);
													if v316 {
														if ((v387 < 16u32)) {
															(v348, v349, v350, v351) = (v365, v387, v359, v360);
															continue 'l65;
														} else {
															(v367, v368, v369) = (v365, v359, v360);
															break 'b66;
														}
													} else {
														(v367, v368, v369) = (v365, v359, v360);
														break 'b66;
													}
												} else {
													(v367, v368, v369) = (v365, v359, v360);
													break 'b66;
												}
											}
										} else {
											(v367, v368, v369) = (v337, v294, v295);
											break 'b66;
										}
									}
									v370 = bsl_r(v315, v367, v296);
									v371 = { let v = words1(v370); let l = words1(splat(15u32 as u32)); let b = bits(&v315); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
									v372 = bsl_r(v315, v371, v297);
									{ let i = words1(iota(0)); stj_u32(v315, v372, |j| (((cx.fp as u64 + 40448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v374 = bsl_r(v315, v367, v298);
									v375 = fla(cx.fp as u64 + 40192, 8);
									{ let i = words1(iota(0)); stj_u32(v315, sub_r(v374, v337), |j| (((cx.fp as u64 + 40192)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v378 = fla(cx.fp as u64 + 40196, 8);
									v379 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
									v380 = (((cx.fp as u64 + 40448).wrapping_add(first(&v315) as u64 * 4)) as *const u32).read_unaligned();
									{ let i = words1(iota(0)); stj_u32(v315, splat(v380 as u32), |j| (((cx.fp as u64 + 40196)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v382 = fla(cx.fp as u64 + 41472, 8);
									cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 40192), &v315, 8);
									(v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408) = (v368, v369, v370, v372, v374, v299, v300, v301, v302, v303, v304, v305, v306, v307);
									break 'b69;
								} else {
									if v316 {
										'b73: {
											v420 = fla(cx.fp as u64 + 40448, 4);
											if v316 {
												(v423, v424, v425, v426) = (v337, 1u32, v299, v300);
												'l72: loop {
													v427 = { let v = words1(v423); let l = words1(splat(v424 as u32)); let b = bits(&v315); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v428 = iota(cx.lid0 % 32);
													v430 = cge_r(v428, splat(v424 as u32));
													v431 = and_r(v315, v430);
													v432 = bic_r(v315, v430);
													v434 = bsl_r(v432, v423, bsl_r(v431, v427, v425));
													v435 = bsl_r(v315, v434, v426);
													v437 = cge_r(v339, splat(v424 as u32));
													v438 = and_r(v315, v437);
													v440 = bsl_r(v438, add_r(v423, v435), v423);
													if v316 {
														v454 = v424.wrapping_shl(1u32 as u32);
														if v316 {
															if ((v454 < 16u32)) {
																(v423, v424, v425, v426) = (v440, v454, v434, v435);
																continue 'l72;
															} else {
																(v442, v443, v444) = (v440, v434, v435);
																break 'b73;
															}
														} else {
															(v442, v443, v444) = (v440, v434, v435);
															break 'b73;
														}
													} else {
														(v442, v443, v444) = (v440, v434, v435);
														break 'b73;
													}
												}
											} else {
												(v442, v443, v444) = (v337, v299, v300);
												break 'b73;
											}
										}
										'b89: {
											v445 = bsl_r(v315, v442, v301);
											{ let i = words1(iota(0)); stj_u32(v315, v445, |j| (((cx.fp as u64 + 40448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v448 = ceq_r(v339, splat(15u32 as u32));
											v449 = and_r(v315, v448);
											v450 = any(&v449);
											if v450 {
												v464 = add64(splat64(v43 as u64), mul64(cat_w(v340, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v465 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
												{ let i = words1(v340); stj_u32(v449, v465, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b89;
											} else {
												break 'b89;
											}
										}
										'b124: {
											if ((v341 <= 16u32)) {
												'b114: {
													v473 = clt_r(v339, splat(v341 as u32));
													v474 = and_r(v315, v473);
													v475 = bic_r(v315, v473);
													v479 = ld_u32(base_on(&v474, 0u64.wrapping_add((v43 as u64))), ix_on(v474, v339), 4);
													v481 = bsl_r(v475, splat(0u32 as u32), bsl_r(v474, v479, v302));
													if v316 {
														(v497, v498, v499, v500) = (v481, 1u32, v303, v304);
														'l113: loop {
															v501 = { let v = words1(v497); let l = words1(splat(v498 as u32)); let b = bits(&v315); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															v502 = iota(cx.lid0 % 32);
															v504 = cge_r(v502, splat(v498 as u32));
															v505 = and_r(v315, v504);
															v506 = bic_r(v315, v504);
															v508 = bsl_r(v506, v497, bsl_r(v505, v501, v499));
															v509 = bsl_r(v315, v508, v500);
															v511 = cge_r(v339, splat(v498 as u32));
															v512 = and_r(v315, v511);
															v514 = bsl_r(v512, add_r(v497, v509), v497);
															if v316 {
																v536 = v498.wrapping_shl(1u32 as u32);
																if v316 {
																	if ((v536 < 16u32)) {
																		(v497, v498, v499, v500) = (v514, v536, v508, v509);
																		continue 'l113;
																	} else {
																		(v516, v517, v518) = (v514, v508, v509);
																		break 'b114;
																	}
																} else {
																	(v516, v517, v518) = (v514, v508, v509);
																	break 'b114;
																}
															} else {
																(v516, v517, v518) = (v514, v508, v509);
																break 'b114;
															}
														}
													} else {
														(v516, v517, v518) = (v481, v303, v304);
														break 'b114;
													}
												}
												v519 = bsl_r(v315, v516, v305);
												v520 = fla(cx.fp as u64 + 40192, 8);
												v521 = sub_r(v519, v481);
												v523 = { let v = words1(v521); let l = words1(and_r(v340, splat(15u32 as u32))); let b = bits(&v315); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v524 = bsl_r(v315, v523, v306);
												v525 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v315, sub_r(add_r(v524, v525), v337), |j| (((cx.fp as u64 + 40192)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v529 = fla(cx.fp as u64 + 40196, 8);
												v530 = { let v = words1(v519); let l = words1(splat(15u32 as u32)); let b = bits(&v315); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v531 = bsl_r(v315, v530, v307);
												{ let i = words1(iota(0)); stj_u32(v315, v531, |j| (((cx.fp as u64 + 40196)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v486, v487, v488, v489, v490, v491) = (v481, v517, v518, v519, v524, v531);
												break 'b124;
											} else {
												'b117: {
													v483 = and_r(v315, v125);
													v484 = any(&v483);
													if v484 {
														'b127: {
															if v484 {
																if ((0u32 < v341)) {
																	(v563, v564) = (0u32, 0u32);
																	'l132: loop {
																		v567 = v43.wrapping_add((((v563 as u64)).wrapping_mul(4u64)));
																		v568 = (((v567 as u64)) as *const u32).read_unaligned();
																		(((v567 as u64)) as *mut u32).write_unaligned(v564);
																		v570 = v564.wrapping_add(v568);
																		if v484 {
																			v583 = v563.wrapping_add(1u32);
																			if v484 {
																				if ((v583 < v341)) {
																					(v563, v564) = (v583, v570);
																					continue 'l132;
																				} else {
																					v572 = v570;
																					break 'b127;
																				}
																			} else {
																				v572 = v570;
																				break 'b127;
																			}
																		} else {
																			v572 = v570;
																			break 'b127;
																		}
																	}
																} else {
																	v572 = 0u32;
																	break 'b127;
																}
															} else {
																v572 = 0u32;
																break 'b127;
															}
														}
														(((v43.wrapping_add((((v341 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v572);
														break 'b117;
													} else {
														break 'b117;
													}
												}
												v547 = fla(cx.fp as u64 + 40192, 8);
												v551 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v315, v340), 4);
												v552 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v315, sub_r(add_r(v551, v552), v337), |j| (((cx.fp as u64 + 40192)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v556 = fla(cx.fp as u64 + 40196, 8);
												v560 = (((v43.wrapping_add((((v341 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stj_u32(v315, splat(v560 as u32), |j| (((cx.fp as u64 + 40196)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v486, v487, v488, v489, v490, v491) = (v302, v303, v304, v305, v306, v307);
												break 'b124;
											}
										}
										v493 = fla(cx.fp as u64 + 40192, 8);
										v494 = fla(cx.fp as u64 + 41472, 8);
										cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 40192), &v315, 8);
										(v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408) = (v294, v295, v296, v297, v298, v443, v444, v445, v486, v487, v488, v489, v490, v491);
										break 'b69;
									} else {
										(v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408) = (v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307);
										break 'b69;
									}
								}
							}
							'b84: {
								v409 = fla(cx.fp as u64 + 41472, 8);
								v410 = fla(cx.fp as u64 + 36864, 8);
								cpyb((cx.fp as u64 + 36864), (cx.fp as u64 + 41472), &v315, 8);
								cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 36864), &v315, 8);
								v413 = cne_r(v337, splat(0u32 as u32));
								v416 = and_r(v413, splat(if ((v289 != 4294967295u32)) { u32::MAX } else { 0 }));
								v417 = and_r(v315, v416);
								v418 = any(&v417);
								if v418 {
									'b91: {
										v591 = v289.wrapping_add(v308);
										v592 = ld_u32(((cx.fp as u64 + 36608)) as *const u8, iota(0), 8);
										v593 = add_r(splat(v591 as u32), v592);
										if v418 {
											(v598, v599) = (0u32, v309);
											'l90: loop {
												v601 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v319));
												v602 = 8u32.wrapping_mul(v598);
												v603 = add_r(v601, splat(v602 as u32));
												v606 = ld_u64((0u64.wrapping_add((v181 as u64))) as *const u8, ix_on(v417, v603), 1);
												v608 = bsl_w(v417, v606, v599);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v417, splat64(v184 as u64), v593, splat(v598 as u32), v608);
												if v418 {
													v615 = v598.wrapping_add(1u32);
													if v418 {
														if ((v615 < 4u32)) {
															(v598, v599) = (v615, v608);
															continue 'l90;
														} else {
															v611 = v608;
															break 'b91;
														}
													} else {
														v611 = v608;
														break 'b91;
													}
												} else {
													v611 = v608;
													break 'b91;
												}
											}
										} else {
											v611 = v309;
											break 'b91;
										}
									}
									'b110: {
										if v418 {
											v623 = 0u32;
											'l109: loop {
												v624 = 4u32.wrapping_add(v623);
												v625 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v417, splat64(v178 as u64), v319, splat(v623 as u32));
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v417, splat64(v184 as u64), v593, splat(v624 as u32), v625);
												if v418 {
													v640 = v623.wrapping_add(1u32);
													if v418 {
														if ((v640 < 3u32)) {
															v623 = v640;
															continue 'l109;
														} else {
															break 'b110;
														}
													} else {
														break 'b110;
													}
												} else {
													break 'b110;
												}
											}
										} else {
											break 'b110;
										}
									}
									v629 = (((v184.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v630 = mul_r(splat(4u32 as u32), v593);
									{ let i = words1(v630); stj_u32(v417, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v629 as u64)).wrapping_add((v184 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v417, splat64(v184 as u64), v593, splat((1i64 as i32) as u32));
									v596 = v611;
									break 'b84;
								} else {
									v596 = v309;
									break 'b84;
								}
							}
							'b102: {
								if v323 {
									v650 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v319)), splat(32u32 as u32));
									v652 = add64(splat64(v181 as u64), cat_w(v650, R([vdupq_n_u32(0); 1])));
									v653 = and_r(v322, v416);
									v654 = bic_r(v322, v416);
									v656 = bsl_r(v654, splat(0u32 as u32), bsl_r(v653, splat(1u32 as u32), v310));
									{ let i = words1(v650); stj_u32(v322, v656, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v660 = v656;
									break 'b102;
								} else {
									v660 = v310;
									break 'b102;
								}
							}
							v661 = fla(cx.fp as u64 + 36612, 8);
							v662 = ld_u32(((cx.fp as u64 + 36612)) as *const u8, iota(0), 8);
							v663 = (((cx.fp as u64 + 36612).wrapping_add(first(&v315) as u64 * 8)) as *const u32).read_unaligned();
							v665 = if any(&v315) { v308.wrapping_add(v663) } else { v308 };
							if v316 {
								v668 = if any(&v315) { v292.wrapping_add(v96) } else { v292 };
								(v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302, v303, v304, v305, v306, v307, v308, v309, v310) = (v315, v668, v337, v395, v396, v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v665, v596, v660);
								continue 'l44;
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i203b36e2834a7d44(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(0u64 as u64)), v3);
			v16 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<1, 2>(cat_w(v14, R([vdupq_n_u32(0); 1]))), splat(63)));
				v30 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = i9a50c5fd025b5535(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2077da920f0a3cb0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v4 = k;
		v15 = (l64(a0)[first(&v4)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v4, v17);
		v19 = (l64(a3)[first(&v4)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v4, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
				if ((((v27.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v37 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v38 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v37 as u32));
					v40 = lda_u32(add64(v38, splat64(320u64 as u64)), v4);
					v41 = add_r(splat(320u32 as u32), v40);
					v43 = lda_u32(add64(v38, splat64(616u64 as u64)), v4);
					v45 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v41, v43).0[r], vdupq_n_s32(-2))));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = cgt_r(v48, splat(0u32 as u32));
			v51 = and_r(v4, v50);
			v52 = bsl_r(v51, v48, splat(0u32 as u32));
			v34 = v52;
			break 'b5;
		} else {
			v32 = i7f7cab56413352e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v15, a1, a2, v19, a4, a5);
			v34 = splat(v32 as u32);
			break 'b5;
		}
	}
	return v34;
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i209c30a782c6eeee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v45: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v122: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u32;
	let mut v141: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v164: u32;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v238: bool;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v195: u32;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v264: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v240: R<1>;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v221: bool;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	v15 = k;
	v45 = 0u32;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 39936);
	{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v15, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v15, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v15, v110);
		v112 = bic_r(v15, v111);
		v113 = any(&v112);
		if v113 {
			'b13: {
				v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v112, v65, v125);
				v128 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v112, v65, v128);
				v131 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v112, v65, v131);
				v134 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = v132.wrapping_add(324u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = (((v135 as u64)) as *const u32).read_unaligned();
				v141 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v137 as u32), v93), splat(0u32 as u32))));
				if ((v134 == 0u32)) {
					v146 = (((v126.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v147 = bsl_r(v112, { let w0 = words1(v93); let w1 = words1(splat(v146 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v149 = (((v126.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v151 = add_r(splat(v149 as u32), mul_r(splat(4u32 as u32), v147));
					v154 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v112, v151), 1);
					v155 = bsl_r(v112, { let w0 = words1(v93); let w1 = words1(splat(v146 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					(v159, v160, v161) = (v154, v155, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v134 == 1u32)) {
						v164 = (((v126.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v166 = add_r(splat(v164 as u32), mul_r(splat(4u32 as u32), v93));
						v169 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v112, v166), 1);
						(v159, v160, v161) = (v169, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v134 == 2u32)) {
							v174 = (((v129.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v176 = splat(if ((v174 == 1u32)) { u32::MAX } else { 0 });
							v177 = and_r(v112, v176);
							v178 = bic_r(v112, v176);
							v180 = (((base_on(&v177, (v126.wrapping_add(536u64) as u64)) as u64)) as *const u32).read_unaligned();
							v182 = add_r(bsl_r(v178, splat(0u32 as u32), splat(v180 as u32)), v93);
							v184 = (((v126.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v186 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), v182));
							v189 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v112, v186), 1);
							(v159, v160, v161) = (v189, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b26: {
								v192 = (((v126.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v193 = bsl_r(v112, { let w0 = words1(v93); let w1 = words1(splat(v192 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
								v195 = (((v126.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v197 = add_r(splat(v195 as u32), mul_r(splat(4u32 as u32), v193));
								v200 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v112, v197), 1);
								v202 = (((v129.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v204 = splat(if ((v202 != 0u32)) { u32::MAX } else { 0 });
								v205 = and_r(v112, v204);
								v206 = bic_r(v112, v204);
								v207 = any(&v205);
								if v207 {
									v210 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v205, v65, v210);
									v214 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v205, { let w0 = words1(v93); let w1 = words1(splat(v192 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
									v217 = ld_u32((0u64.wrapping_add((v211 as u64))) as *const u8, ix_on(v205, v214), 1);
									v220 = v217;
									break 'b26;
								} else {
									v220 = splat(v45 as u32);
									break 'b26;
								}
							}
							'b33: {
								v221 = any(&v206);
								if v221 {
									v224 = bsl_r(v206, bsl_r(v206, { let w0 = words1(v93); let w1 = words1(splat(v192 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v220);
									v227 = v224;
									break 'b33;
								} else {
									v227 = v220;
									break 'b33;
								}
							}
							v231 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v227), splat(1u32 as u32))));
							v234 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v112, v231), 1);
							(v159, v160, v161) = (v200, v227, v234);
							break 'b13;
						}
					}
				}
			}
			(v236, v237) = (v112, splat(0u32 as u32));
			'l16: loop {
				'b25: {
					v238 = any(&v236);
					if v238 {
						v258 = clt_r(v237, splat(v136 as u32));
						v259 = and_r(v236, v258);
						v260 = any(&v259);
						if v260 {
							v264 = add_r(v141, mul_r(splat(4u32 as u32), v237));
							{ let i = words1(v264); stj_u32(v259, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v268 = bic_r(v259, v111);
							v269 = any(&v268);
							if v269 {
								v273 = bsl_r(v268, add_r(v237, splat(1u32 as u32)), v237);
								(v236, v237) = (v268, v273);
								continue 'l16;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					} else {
						break 'b25;
					}
				}
				v240 = add_r(v141, splat(0u32 as u32));
				{ let i = words1(v240); stj_u32(v112, v159, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v244 = add_r(v141, splat(4u32 as u32));
				{ let i = words1(v244); stj_u32(v112, v160, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v248 = add_r(v141, splat(8u32 as u32));
				{ let i = words1(v248); stj_u32(v112, splat(1u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v253 = splat(if ((v136 > 4u32)) { u32::MAX } else { 0 });
				v254 = and_r(v112, v253);
				v255 = any(&v254);
				if v255 {
					v276 = add_r(v141, splat(16u32 as u32));
					{ let i = words1(v276); stj_u32(v254, v161, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20ad3b6d0b1cc244(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<1>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a3)[first(&v1)] as u64);
		v15 = eq64(a3, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = fla(cx.fp as u64 + 7424, 208);
				v21 = fla(cx.fp as u64 + 14080, 208);
				v22 = any(&v12);
				if v22 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
					v29 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v9, a1, a2, true);
					v33 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v1, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v1, 208);
				v37 = fla(cx.fp as u64 + 20736, 64);
				v38 = a1.wrapping_add(4u64);
				v39 = (((v38 as u64)) as *const u32).read_unaligned();
				v40 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v39 as u32));
				v41 = fla(cx.fp as u64 + 7628, 208);
				v42 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v43 = fla(cx.fp as u64 + 22784, 64);
				v44 = (l64(v40)[first(&v1)] as u64);
				v46 = eq64(v40, splat64(v44 as u64));
				v47 = bic_r(v1, v46);
				v48 = any(&v47);
				if v48 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v40, v42);
					v51 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v44, v42);
					v55 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v1, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v1, 64);
			v59 = (((v38 as u64)) as *const u32).read_unaligned();
			v60 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, splat(v59 as u32));
			v61 = i2fa6dcc9a8281d10(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v20, v37, a5);
			v26 = v61;
			break 'b5;
		} else {
			v24 = i6e5bc2fbd97fc137(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, v13, a4, a5);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `drop_parts_drop_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20c26c3deddc31b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i20cc4cc832b1411d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = i22c1c3052a9a329b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(splat(a2 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(splat(a2 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
}

