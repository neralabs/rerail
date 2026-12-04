//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d0cf561193263f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v88: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v4, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v4, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v4, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v4, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v38);
		v40 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v4, 64);
		v42 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v4);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
				v52 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v47);
				v56 = lda_u32(add64(v50, splat64(24u64 as u64)), v47);
				v58 = clt_r(v56, v54);
				v59 = bic_r(v47, v58);
				v60 = bsl_r(v59, splat(0u32 as u32), v54);
				v61 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
				v62 = fla(cx.fp as u64 + 25088, 216);
				v63 = (l64(v11)[first(&v47)] as u64);
				v65 = eq64(v11, splat64(v63 as u64));
				v66 = bic_r(v47, v65);
				v67 = any(&v66);
				if v67 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v11);
					v73 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v63);
					v77 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v77 as u64); 16], &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v80 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v81 = fla(cx.fp as u64 + 32000, 216);
				if v67 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v11);
					v84 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v63);
					v88 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v88 as u64); 16], &v47, 216);
					break 'b12;
				}
			}
			v92 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v93 = add_r(v80, v92);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
			v95 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(4u64 as u64)), v47);
			v98 = mul_r(v93, v97);
			v100 = lda_u32(add64(v61, splat64(32u64 as u64)), v47);
			v102 = clt_r(v100, v98);
			v103 = bic_r(v47, v102);
			v106 = bsl_r(v47, add_r(v60, bsl_r(v103, splat(0u32 as u32), v98)), splat(0u32 as u32));
			v70 = v106;
			break 'b8;
		} else {
			v70 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v70;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8f9758e33e93afa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic90e569176a7c936(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u64;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v209: u64;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73216);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words1(v55)[first(&v59)] as u32);
				v65 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(16u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v124 = fla(cx.fp as u64 + 26624, 208);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 75776, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v120, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 37632, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56320, 64);
					cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 40960, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						ie41ace405800b064(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						ie9601eca27612266(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44288, 352);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						i4c92c282cde5d128(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v120, 352);
						break 'b18;
					} else {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v170, v187, v192, v197);
						v209 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v209 as u64); 16], &v120, 352);
						break 'b18;
					}
				}
				iea2cbef1a93e8c1c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v186, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i0c62a871264fe969(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic963ffd4748bc37a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v188: R<2>;
	let mut v192: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v202: R<1>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: bool;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v236: R<1>;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v259: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v273: R<1>;
	let mut v283: bool;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v297: R<1>;
	let mut v299: u32;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v840: u32;
	let mut v841: R<1>;
	let mut v842: R<2>;
	let mut v844: R<2>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v321: R<1>;
	let mut v322: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v353: bool;
	let mut v851: bool;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v342: R<1>;
	let mut v361: u32;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v355: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v853: R<1>;
	let mut v1006: bool;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: bool;
	let mut v1008: R<1>;
	let mut v389: u32;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	let mut v879: R<1>;
	let mut v902: u32;
	let mut v903: u64;
	let mut v904: u32;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v911: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<2>;
	let mut v914: R<1>;
	let mut v915: R<2>;
	let mut v1016: u32;
	let mut v1017: u32;
	let mut v1018: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v430: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v921: bool;
	let mut v1026: R<1>;
	let mut v1022: R<1>;
	let mut v1024: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v884: u32;
	let mut v885: u32;
	let mut v887: R<1>;
	let mut v890: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v991: u32;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: bool;
	let mut v1063: u32;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<2>;
	let mut v1069: R<2>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v438: u32;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v1034: u32;
	let mut v1035: R<1>;
	let mut v1040: R<1>;
	let mut v1042: R<2>;
	let mut v1046: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v423: R<1>;
	let mut v460: bool;
	let mut v895: R<1>;
	let mut v936: R<1>;
	let mut v938: R<1>;
	let mut v941: R<1>;
	let mut v1052: R<1>;
	let mut v1053: bool;
	let mut v1076: bool;
	let mut v1205: u64;
	let mut v1206: u64;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v1056: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v1078: R<1>;
	let mut v473: u32;
	let mut v475: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: u32;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v464: bool;
	let mut v946: u32;
	let mut v947: u32;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v1092: u32;
	let mut v1093: u32;
	let mut v1094: bool;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: R<1>;
	let mut v1084: bool;
	let mut v500: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v1097: R<1>;
	let mut v1099: R<1>;
	let mut v1102: R<1>;
	let mut v1118: u32;
	let mut v1119: u64;
	let mut v1120: u32;
	let mut v1121: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1127: R<1>;
	let mut v1135: R<1>;
	let mut v1136: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<2>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v594: R<1>;
	let mut v595: u64;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v962: R<1>;
	let mut v967: R<1>;
	let mut v968: R<1>;
	let mut v969: bool;
	let mut v972: R<1>;
	let mut v973: R<2>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: bool;
	let mut v1141: bool;
	let mut v515: u32;
	let mut v516: u32;
	let mut v517: u32;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v602: R<1>;
	let mut v603: bool;
	let mut v977: u32;
	let mut v978: u32;
	let mut v980: R<1>;
	let mut v981: u32;
	let mut v984: R<2>;
	let mut v974: R<1>;
	let mut v975: bool;
	let mut v1111: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: bool;
	let mut v1197: u32;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v522: bool;
	let mut v584: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v988: R<1>;
	let mut v1149: u32;
	let mut v1150: u32;
	let mut v1151: bool;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v615: u32;
	let mut v616: u64;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v1158: R<1>;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v580: R<1>;
	let mut v540: u32;
	let mut v541: u64;
	let mut v543: u32;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: u32;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v621: bool;
	let mut v1159: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: bool;
	let mut v557: bool;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v1166: u32;
	let mut v1167: R<1>;
	let mut v1172: R<1>;
	let mut v1174: R<2>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1181: R<1>;
	let mut v1183: R<2>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<2>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v636: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v1190: R<1>;
	let mut v1191: bool;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v565: R<1>;
	let mut v645: R<1>;
	let mut v657: bool;
	let mut v1194: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: bool;
	let mut v667: u32;
	let mut v669: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v675: u32;
	let mut v677: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v711: u32;
	let mut v712: u32;
	let mut v713: u32;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v718: bool;
	let mut v832: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v828: R<1>;
	let mut v731: u32;
	let mut v732: u32;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v741: u32;
	let mut v742: u64;
	let mut v744: u32;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v751: u32;
	let mut v753: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: bool;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: bool;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v765: R<1>;
	let mut v767: R<2>;
	let mut v770: R<1>;
	let mut v774: R<1>;
	let mut v778: R<1>;
	let mut v780: R<2>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v815: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v804: R<1>;
	let mut v806: R<1>;
	let mut v824: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64 + 7936);
	v88 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64 + 48640);
	{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			'b13: {
				v147 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v147);
				v150 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v151 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v150);
				v153 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v153);
				v156 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v156);
				v159 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v159);
				v162 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v162);
				v164 = (((v104 as u64)) as *const u32).read_unaligned();
				v166 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v168 = (((v160.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v169 = fla(cx.fp as u64 + 22528, 48);
				v170 = v101.wrapping_add(56u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v171);
				v173 = v101.wrapping_add(60u64);
				v174 = (((v173 as u64)) as *const u32).read_unaligned();
				v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v174);
				v176 = fla(cx.fp as u64 + 24064, 48);
				v178 = splat(if ((v172 == v172)) { u32::MAX } else { 0 });
				v179 = bic_r(v134, v178);
				v181 = splat(if ((v175 == v175)) { u32::MAX } else { 0 });
				v182 = bic_r(v134, v181);
				v183 = orr_r(v179, v182);
				v184 = any(&v183);
				if v184 {
					ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v101, splat64(v172 as u64), splat64(v175 as u64), 5u32, v166, 2u32);
					v188 = fla(cx.fp as u64 + 34816, 48);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v134, 48);
					break 'b13;
				} else {
					i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v101, v172, v175, 5u32, v166, 2u32);
					v192 = (cx.fp as u64 + 34816);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v192 as u64); 16], &v134, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v134, 48);
			(v197, v198, v199) = (v134, splat(0u32 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v200 = any(&v197);
					if v200 {
						v213 = clt_r(v198, splat(v168 as u32));
						v214 = and_r(v197, v213);
						v215 = any(&v214);
						if v215 {
							'b24: {
								v218 = (words1(v198)[first(&v214)] as u32);
								v219 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v148, v157, v160, v218, v164, v166);
								v220 = (v219 != 4294967295u32);
								if v220 {
									v223 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v148, v157, v160, v218, v164);
									v224 = bsl_r(v214, v223, splat(if v220 { u32::MAX } else { 0 }));
									v227 = v224;
									break 'b24;
								} else {
									v227 = splat(if v220 { u32::MAX } else { 0 });
									break 'b24;
								}
							}
							v228 = v227;
							v229 = and_r(v214, v228);
							v231 = bsl_r(v229, add_r(v199, splat(1u32 as u32)), v199);
							v232 = bic_r(v214, v133);
							v233 = any(&v232);
							if v233 {
								v236 = bsl_r(v232, add_r(v198, splat(1u32 as u32)), v198);
								(v197, v198, v199) = (v232, v236, v231);
								continue 'l14;
							} else {
								v202 = v231;
								break 'b19;
							}
						} else {
							v202 = v199;
							break 'b19;
						}
					} else {
						v202 = v199;
						break 'b19;
					}
				}
				'b25: {
					v203 = (((v170 as u64)) as *const u32).read_unaligned();
					v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v134, v87, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = cgt_r(v202, splat(0u32 as u32));
					v208 = v207;
					v209 = and_r(v134, v208);
					v210 = any(&v209);
					if v210 {
						v243 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v209, v112, 14u32, cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v206 as u32), v202))), R([vdupq_n_u32(0); 1])));
						v245 = bsl_r(v209, ceq_r(v243, R([vdupq_n_u32(0); 1])), v207);
						v248 = v245;
						break 'b25;
					} else {
						v248 = v207;
						break 'b25;
					}
				}
				v249 = v248;
				v250 = and_r(v134, v249);
				v251 = orr_r(v133, v250);
				v252 = bic_r(v134, v251);
				v253 = any(&v252);
				if v253 {
					'b33: {
						v255 = (((v170 as u64)) as *const u32).read_unaligned();
						v256 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v252, v87, v255);
						v258 = (((v256.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
						v259 = (v258 != 0u32);
						v260 = splat(if v259 { u32::MAX } else { 0 });
						v261 = and_r(v252, v260);
						v262 = v256.wrapping_add(360u64);
						v263 = (((base_on(&v261, (v262 as u64)) as u64)) as *const u32).read_unaligned();
						v266 = splat(if ((v259 & ((v263 == 0u32)))) { u32::MAX } else { 0 });
						v267 = and_r(v252, v266);
						v268 = any(&v267);
						if v268 {
							(v277, v278, v279, v280, v281, v282) = (v267, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l32: loop {
								'b40: {
									v283 = any(&v277);
									if v283 {
										v291 = clt_r(v278, splat(8u32 as u32));
										v292 = and_r(v277, v291);
										v293 = any(&v292);
										if v293 {
											'b49: {
												v297 = add_r(splat(v166.wrapping_mul(8u32) as u32), v278);
												v299 = (((v157.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
												v302 = add_r(add_r(splat(v299 as u32), mul_r(splat(128u32 as u32), v297)), splat(8u32 as u32));
												v305 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v292, v302), 1);
												v307 = bsl_r(v292, cne_r(v305, splat(0u32 as u32)), v279);
												v309 = ceq_r(v307, R([vdupq_n_u32(0); 1]));
												v310 = and_r(v292, v309);
												v311 = bic_r(v292, v310);
												v312 = bic_r(v311, v251);
												v313 = any(&v312);
												if v313 {
													v316 = bsl_r(v312, splat(if true { u32::MAX } else { 0 }), v280);
													v317 = add_r(splat(5u32 as u32), v278);
													v321 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v312, v317), 4);
													v322 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v312, v87, v321);
													v324 = lda_u32(add64(v322, splat64(328u64 as u64)), v312);
													v326 = bsl_r(v312, ceq_r(v324, splat(810440018u32 as u32)), v281);
													v327 = v326;
													v328 = and_r(v312, v327);
													v330 = lda_u32(add64(v322, splat64(332u64 as u64)), v328);
													v332 = bsl_r(v328, add_r(v282, v330), v282);
													(v335, v336, v337) = (v316, v326, v332);
													break 'b49;
												} else {
													(v335, v336, v337) = (v280, v281, v282);
													break 'b49;
												}
											}
											v338 = bic_r(v292, v251);
											v339 = any(&v338);
											if v339 {
												v342 = bsl_r(v338, add_r(v278, splat(1u32 as u32)), v278);
												(v277, v278, v279, v280, v281, v282) = (v338, v342, v307, v335, v336, v337);
												continue 'l32;
											} else {
												(v285, v286) = (v337, v335);
												break 'b40;
											}
										} else {
											(v285, v286) = (v282, v280);
											break 'b40;
										}
									} else {
										(v285, v286) = (v282, v280);
										break 'b40;
									}
								}
								v287 = bic_r(v267, v251);
								v288 = any(&v287);
								if v288 {
									(v347, v348, v349, v350, v351, v352) = (v287, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v285);
									'l50: loop {
										'b63: {
											v353 = any(&v347);
											if v353 {
												v361 = (((v157.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v362 = bsl_r(v347, splat(v361 as u32), v349);
												v364 = clt_r(v348, v362);
												v365 = and_r(v347, v364);
												v366 = any(&v365);
												if v366 {
													'b80: {
														v369 = mul_r(splat(8u32 as u32), v348);
														v372 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v369, splat(4u32 as u32))));
														v375 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v365, v372), 1);
														v376 = bsl_r(v365, v375, v350);
														v377 = cne_r(v376, splat(4294967295u32 as u32));
														v378 = v377;
														v379 = and_r(v365, v378);
														v382 = and_r(v377, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v376.0[r], vdupq_n_s32(-3)))), splat(v166 as u32)));
														v383 = v382;
														v384 = and_r(v365, v383);
														v385 = any(&v384);
														if v385 {
															v389 = (((v157.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v392 = add_r(add_r(splat(v389 as u32), mul_r(splat(128u32 as u32), v376)), splat(8u32 as u32));
															v395 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v384, v392), 1);
															v397 = bsl_r(v384, cne_r(v395, splat(0u32 as u32)), v382);
															v400 = v397;
															break 'b80;
														} else {
															v400 = v382;
															break 'b80;
														}
													}
													'b102: {
														v401 = v400;
														v402 = and_r(v365, v401);
														v403 = any(&v402);
														if v403 {
															v407 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v369, splat(2u32 as u32))));
															v410 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v402, v407), 1);
															v411 = bsl_r(v402, v410, v351);
															v412 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v402, v87, v411);
															v414 = bsl_r(v402, add_r(v352, v412), v352);
															(v417, v418) = (v411, v414);
															break 'b102;
														} else {
															(v417, v418) = (v351, v352);
															break 'b102;
														}
													}
													v419 = bic_r(v365, v251);
													v420 = any(&v419);
													if v420 {
														v423 = bsl_r(v419, add_r(v348, splat(1u32 as u32)), v348);
														(v347, v348, v349, v350, v351, v352) = (v419, v423, v362, v376, v417, v418);
														continue 'l50;
													} else {
														v355 = v418;
														break 'b63;
													}
												} else {
													v355 = v352;
													break 'b63;
												}
											} else {
												v355 = v352;
												break 'b63;
											}
										}
										v356 = v286;
										v357 = and_r(v287, v356);
										v358 = any(&v357);
										if v358 {
											(v428, v429) = (v357, splat(16u32 as u32));
											'l81: loop {
												'b105: {
													v430 = any(&v428);
													if v430 {
														v442 = clt_r(v429, mul_r(splat(2u32 as u32), v355));
														v443 = and_r(v428, v442);
														v444 = any(&v443);
														if v444 {
															v448 = bsl_r(v443, mul_r(v429, splat(2u32 as u32)), v429);
															v449 = bic_r(v443, v251);
															(v428, v429) = (v449, v448);
															continue 'l81;
														} else {
															break 'b105;
														}
													} else {
														break 'b105;
													}
												}
												v432 = bic_r(v357, v251);
												v434 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v429));
												v436 = add_r(add_r(v434, splat(4u32 as u32)), splat(160u32 as u32));
												v438 = (((base_on(&v432, (v148.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												(v452, v453, v454, v455, v456, v457, v458, v459) = (v432, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v436);
												'l117: loop {
													'b137: {
														v460 = any(&v452);
														if v460 {
															v467 = clt_r(v453, splat(v438 as u32));
															v468 = and_r(v452, v467);
															v469 = any(&v468);
															if v469 {
																v473 = (((v148.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																v475 = add_r(splat(v473 as u32), mul_r(splat(4u32 as u32), v453));
																v478 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v468, v475), 1);
																v479 = bsl_r(v468, v478, v454);
																v481 = (((v148.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v483 = add_r(splat(v481 as u32), mul_r(splat(4u32 as u32), v479));
																v486 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v468, v483), 1);
																v487 = bsl_r(v468, v486, v455);
																v488 = add_r(v487, splat(24u32 as u32));
																v491 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v468, v488), 1);
																(v494, v495, v496, v497, v498, v499) = (v468, splat(1u32 as u32), v456, v457, v458, v459);
																'l143: loop {
																	'b162: {
																		v500 = any(&v494);
																		if v500 {
																			v510 = clt_r(v495, v491);
																			v511 = and_r(v494, v510);
																			v512 = any(&v511);
																			if v512 {
																				'b185: {
																					v515 = (words1(v453)[first(&v511)] as u32);
																					v516 = (words1(v495)[first(&v511)] as u32);
																					v517 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v511, v148, v157, v166, v515, v516);
																					if ((v517 == 0u32)) {
																						(v527, v528, v529, v530) = (v496, v497, v498, v499);
																						break 'b185;
																					} else {
																						v522 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v511, v148, v157, v166, v515, v516, v517);
																						if ((!v522)) {
																							(v527, v528, v529, v530) = (v496, v497, v498, v499);
																							break 'b185;
																						} else {
																							if v512 {
																								v540 = (((v101.wrapping_add((((5u32.wrapping_add(((v517.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																								v541 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v511, v87, v540);
																								v543 = (((v541.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																								v545 = bsl_r(v511, splat(if ((v543 == 810440018u32)) { u32::MAX } else { 0 }), v496);
																								v546 = v545;
																								v547 = and_r(v511, v546);
																								v548 = bic_r(v511, v546);
																								v550 = (((base_on(&v547, (v541.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																								v552 = bsl_r(v548, splat(0u32 as u32), bsl_r(v547, splat(v550 as u32), v497));
																								(v555, v556) = (v511, splat(16u32 as u32));
																								'l200: loop {
																									'b213: {
																										v557 = any(&v555);
																										if v557 {
																											v569 = clt_r(v556, mul_r(splat(2u32 as u32), v552));
																											v570 = and_r(v555, v569);
																											v571 = any(&v570);
																											if v571 {
																												v575 = bsl_r(v570, mul_r(v556, splat(2u32 as u32)), v556);
																												v576 = bic_r(v570, v251);
																												(v555, v556) = (v576, v575);
																												continue 'l200;
																											} else {
																												break 'b213;
																											}
																										} else {
																											break 'b213;
																										}
																									}
																									v559 = bic_r(v511, v251);
																									v561 = bsl_r(v559, add_r(v498, splat(1u32 as u32)), v498);
																									v565 = bsl_r(v559, add_r(v499, mul_r(splat(4u32 as u32), add_r(v556, v552))), v499);
																									(v527, v528, v529, v530) = (v545, v552, v561, v565);
																									break 'b185;
																								}
																							} else {
																								(v527, v528, v529, v530) = (v496, v497, v498, v499);
																								break 'b185;
																							}
																						}
																					}
																				}
																				v531 = bic_r(v511, v251);
																				v532 = any(&v531);
																				if v532 {
																					v580 = bsl_r(v531, add_r(v495, splat(1u32 as u32)), v495);
																					(v494, v495, v496, v497, v498, v499) = (v531, v580, v527, v528, v529, v530);
																					continue 'l143;
																				} else {
																					(v502, v503, v504, v505) = (v527, v528, v529, v530);
																					break 'b162;
																				}
																			} else {
																				(v502, v503, v504, v505) = (v496, v497, v498, v499);
																				break 'b162;
																			}
																		} else {
																			(v502, v503, v504, v505) = (v496, v497, v498, v499);
																			break 'b162;
																		}
																	}
																	v506 = bic_r(v468, v251);
																	v507 = any(&v506);
																	if v507 {
																		v584 = bsl_r(v506, add_r(v453, splat(1u32 as u32)), v453);
																		(v452, v453, v454, v455, v456, v457, v458, v459) = (v506, v584, v479, v487, v502, v503, v504, v505);
																		continue 'l117;
																	} else {
																		(v462, v463) = (v504, v505);
																		break 'b137;
																	}
																}
															} else {
																(v462, v463) = (v458, v459);
																break 'b137;
															}
														} else {
															(v462, v463) = (v458, v459);
															break 'b137;
														}
													}
													v464 = any(&v432);
													if v464 {
														'b163: {
															v588 = cgt_r(v462, splat(8u32 as u32));
															v589 = and_r(v432, v588);
															v590 = any(&v589);
															if v590 {
																{ let a = [(v256.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v589); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v595 = v112.wrapping_add(360u64);
																(((v595 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v598 = orr_r(v251, v589);
																v601 = v598;
																break 'b163;
															} else {
																v601 = v251;
																break 'b163;
															}
														}
														v602 = bic_r(v432, v601);
														v603 = any(&v602);
														if v603 {
															v606 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v602, v112, 15u32, cat_w(v463, R([vdupq_n_u32(0); 1])));
															v608 = ceq_r(v606, R([vdupq_n_u32(0); 1]));
															v609 = and_r(v602, v608);
															v610 = orr_r(v601, v609);
															v611 = bic_r(v602, v610);
															v612 = any(&v611);
															if v612 {
																v615 = (((v173 as u64)) as *const u32).read_unaligned();
																v616 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v611, v87, v615);
																(v619, v620) = (v611, splat(0u32 as u32));
																'l198: loop {
																	'b209: {
																		v621 = any(&v619);
																		if v621 {
																			v630 = clt_r(v620, v429);
																			v631 = and_r(v619, v630);
																			v632 = any(&v631);
																			if v632 {
																				v636 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v620));
																				{ let i = words1(v636); stj_u32(v631, splat(0u32 as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v640 = bic_r(v631, v610);
																				v641 = any(&v640);
																				if v641 {
																					v645 = bsl_r(v640, add_r(v620, splat(1u32 as u32)), v620);
																					(v619, v620) = (v640, v645);
																					continue 'l198;
																				} else {
																					break 'b209;
																				}
																			} else {
																				break 'b209;
																			}
																		} else {
																			break 'b209;
																		}
																	}
																	(((v616.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v611)] as u32));
																	{ let i = words1(v434); stj_u32(v611, v462, |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v611, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v436);
																	'l216: loop {
																		'b223: {
																			v657 = any(&v648);
																			if v657 {
																				v661 = clt_r(v649, splat(v438 as u32));
																				v662 = and_r(v648, v661);
																				v663 = any(&v662);
																				if v663 {
																					v667 = (((v148.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																					v669 = add_r(splat(v667 as u32), mul_r(splat(4u32 as u32), v649));
																					v672 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v662, v669), 1);
																					v673 = bsl_r(v662, v672, v650);
																					v675 = (((v148.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																					v677 = add_r(splat(v675 as u32), mul_r(splat(4u32 as u32), v673));
																					v680 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v662, v677), 1);
																					v681 = bsl_r(v662, v680, v651);
																					v682 = add_r(v681, splat(24u32 as u32));
																					v685 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v662, v682), 1);
																					(v688, v689, v690, v691, v692, v693, v694) = (v662, splat(1u32 as u32), v652, v653, v654, v655, v656);
																					'l224: loop {
																						'b231: {
																							v695 = any(&v688);
																							if v695 {
																								v706 = clt_r(v689, v685);
																								v707 = and_r(v688, v706);
																								v708 = any(&v707);
																								if v708 {
																									'b236: {
																										v711 = (words1(v649)[first(&v707)] as u32);
																										v712 = (words1(v689)[first(&v707)] as u32);
																										v713 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v707, v148, v157, v166, v711, v712);
																										if ((v713 == 0u32)) {
																											(v723, v724, v725, v726, v727) = (v690, v691, v692, v693, v694);
																											break 'b236;
																										} else {
																											v718 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v707, v148, v157, v166, v711, v712, v713);
																											if ((!v718)) {
																												(v723, v724, v725, v726, v727) = (v690, v691, v692, v693, v694);
																												break 'b236;
																											} else {
																												if v708 {
																													v731 = v713.wrapping_sub(1u32);
																													v732 = (v731 & 255u32);
																													v733 = bsl_r(v707, v434, v690);
																													v734 = add_r(v733, splat(4u32 as u32));
																													v736 = add_r(v734, mul_r(splat(20u32 as u32), v691));
																													v741 = (((v101.wrapping_add((((5u32.wrapping_add(v732) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																													v742 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v707, v87, v741);
																													v744 = (((v742.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																													v746 = bsl_r(v707, splat(if ((v744 == 810440018u32)) { u32::MAX } else { 0 }), v692);
																													v747 = v746;
																													v748 = and_r(v707, v747);
																													v749 = bic_r(v707, v747);
																													v751 = (((base_on(&v748, (v742.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																													v753 = bsl_r(v749, splat(0u32 as u32), bsl_r(v748, splat(v751 as u32), v693));
																													(v756, v757) = (v707, splat(16u32 as u32));
																													'l243: loop {
																														'b248: {
																															v758 = any(&v756);
																															if v758 {
																																v787 = clt_r(v757, mul_r(splat(2u32 as u32), v753));
																																v788 = and_r(v756, v787);
																																v789 = any(&v788);
																																if v789 {
																																	v793 = bsl_r(v788, mul_r(v757, splat(2u32 as u32)), v757);
																																	v794 = bic_r(v788, v610);
																																	(v756, v757) = (v794, v793);
																																	continue 'l243;
																																} else {
																																	break 'b248;
																																}
																															} else {
																																break 'b248;
																															}
																														}
																														v760 = bic_r(v707, v610);
																														v761 = add_r(v736, splat(0u32 as u32));
																														{ let i = words1(v761); stj_u32(v760, splat(v732 as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v765 = add_r(v736, splat(4u32 as u32));
																														v767 = add64(splat64(v616 as u64), cat_w(v765, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v765); stj_u32(v760, splat(v731.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v770 = add_r(v736, splat(8u32 as u32));
																														{ let i = words1(v770); stj_u32(v760, v757, |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v774 = add_r(v736, splat(12u32 as u32));
																														{ let i = words1(v774); stj_u32(v760, v694, |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v778 = add_r(v736, splat(16u32 as u32));
																														v780 = add64(splat64(v616 as u64), cat_w(v778, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v778); stj_u32(v760, add_r(v694, mul_r(splat(4u32 as u32), v757)), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														(v797, v798) = (v760, splat(0u32 as u32));
																														'l249: loop {
																															'b254: {
																																v799 = any(&v797);
																																if v799 {
																																	v809 = clt_r(v798, v757);
																																	v810 = and_r(v797, v809);
																																	v811 = any(&v810);
																																	if v811 {
																																		v815 = add_r(v694, mul_r(splat(4u32 as u32), v798));
																																		{ let i = words1(v815); stj_u32(v810, splat(0u32 as u32), |j| ((0u64.wrapping_add((v616 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																		v819 = bic_r(v810, v610);
																																		v820 = any(&v819);
																																		if v820 {
																																			v824 = bsl_r(v819, add_r(v798, splat(1u32 as u32)), v798);
																																			(v797, v798) = (v819, v824);
																																			continue 'l249;
																																		} else {
																																			break 'b254;
																																		}
																																	} else {
																																		break 'b254;
																																	}
																																} else {
																																	break 'b254;
																																}
																															}
																															v804 = bsl_r(v760, add_r(v694, mul_r(splat(4u32 as u32), add_r(v757, v753))), v694);
																															v806 = bsl_r(v760, add_r(v691, splat(1u32 as u32)), v691);
																															(v723, v724, v725, v726, v727) = (v733, v806, v746, v753, v804);
																															break 'b236;
																														}
																													}
																												} else {
																													(v723, v724, v725, v726, v727) = (v690, v691, v692, v693, v694);
																													break 'b236;
																												}
																											}
																										}
																									}
																									v728 = bic_r(v707, v610);
																									v729 = any(&v728);
																									if v729 {
																										v828 = bsl_r(v728, add_r(v689, splat(1u32 as u32)), v689);
																										(v688, v689, v690, v691, v692, v693, v694) = (v728, v828, v723, v724, v725, v726, v727);
																										continue 'l224;
																									} else {
																										(v697, v698, v699, v700, v701) = (v723, v724, v725, v726, v727);
																										break 'b231;
																									}
																								} else {
																									(v697, v698, v699, v700, v701) = (v690, v691, v692, v693, v694);
																									break 'b231;
																								}
																							} else {
																								(v697, v698, v699, v700, v701) = (v690, v691, v692, v693, v694);
																								break 'b231;
																							}
																						}
																						v702 = bic_r(v662, v610);
																						v703 = any(&v702);
																						if v703 {
																							v832 = bsl_r(v702, add_r(v649, splat(1u32 as u32)), v649);
																							(v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v702, v832, v673, v681, v697, v698, v699, v700, v701);
																							continue 'l216;
																						} else {
																							break 'b223;
																						}
																					}
																				} else {
																					break 'b223;
																				}
																			} else {
																				break 'b223;
																			}
																		}
																		if v612 {
																			(((v262 as u64)) as *mut u32).write_unaligned((words1(v429)[last(&v611)] as u32));
																			v273 = v610;
																			break 'b33;
																		} else {
																			v273 = v610;
																			break 'b33;
																		}
																	}
																}
															} else {
																v273 = v610;
																break 'b33;
															}
														} else {
															v273 = v601;
															break 'b33;
														}
													} else {
														v273 = v251;
														break 'b33;
													}
												}
											}
										} else {
											v273 = v251;
											break 'b33;
										}
									}
								} else {
									v273 = v251;
									break 'b33;
								}
							}
						} else {
							v273 = v251;
							break 'b33;
						}
					}
					v274 = bic_r(v252, v273);
					v275 = any(&v274);
					if v275 {
						'b48: {
							if v275 {
								(v840, v841, v842) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
								'l47: loop {
									(v848, v849, v850) = (v274, splat(0u32 as u32), splat(0u32 as u32));
									'l51: loop {
										'b66: {
											v851 = any(&v848);
											if v851 {
												v862 = clt_r(v849, splat(v168 as u32));
												v863 = and_r(v848, v862);
												v864 = any(&v863);
												if v864 {
													'b82: {
														v867 = i6199b835674888e8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v863, splat64(v87 as u64), splat64(v148 as u64), splat64(v151 as u64), splat64(v154 as u64), splat64(v157 as u64), v169, splat64(v160 as u64), splat64(v163 as u64), v849, v164, v166);
														v868 = cne_r(v867, splat(4294967295u32 as u32));
														v869 = v868;
														v870 = and_r(v863, v869);
														v871 = any(&v870);
														if v871 {
															v874 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v870, splat64(v148 as u64), splat64(v157 as u64), splat64(v160 as u64), v849, v164);
															v876 = bsl_r(v870, ceq_r(v874, splat(v840 as u32)), v868);
															v879 = v876;
															break 'b82;
														} else {
															v879 = v868;
															break 'b82;
														}
													}
													'b106: {
														v880 = v879;
														v881 = and_r(v863, v880);
														v882 = any(&v881);
														if v882 {
															v884 = (words1(v867)[first(&v881)] as u32);
															v885 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v881, v163, v884);
															v887 = bsl_r(v881, add_r(v850, splat(v885 as u32)), v850);
															v890 = v887;
															break 'b106;
														} else {
															v890 = v850;
															break 'b106;
														}
													}
													v891 = bic_r(v863, v273);
													v892 = any(&v891);
													if v892 {
														v895 = bsl_r(v891, add_r(v849, splat(1u32 as u32)), v849);
														(v848, v849, v850) = (v891, v895, v890);
														continue 'l51;
													} else {
														v853 = v890;
														break 'b66;
													}
												} else {
													v853 = v850;
													break 'b66;
												}
											} else {
												v853 = v850;
												break 'b66;
											}
										}
										'b84: {
											v855 = ceq_r(v853, splat(0u32 as u32));
											v856 = and_r(v274, v855);
											v857 = bic_r(v274, v856);
											v858 = bic_r(v857, v273);
											v859 = any(&v858);
											if v859 {
												v902 = (((v101.wrapping_add((((5u32.wrapping_add(v840) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v903 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v858, v87, v902);
												v904 = (words1(v853)[first(&v858)] as u32);
												v905 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v858, splat64(v903 as u64), v904);
												v907 = ceq_r(v905, splat(4294967295u32 as u32));
												v908 = and_r(v858, v907);
												v909 = bic_r(v858, v907);
												v911 = bsl_r(v909, v905, bsl_r(v908, splat(268435455u32 as u32), v841));
												(v917, v918, v919, v920) = (v858, splat(0u32 as u32), v911, v842);
												'l83: loop {
													v921 = any(&v917);
													if v921 {
														v924 = clt_r(v918, splat(v168 as u32));
														v925 = and_r(v917, v924);
														v926 = any(&v925);
														if v926 {
															'b130: {
																v929 = i6199b835674888e8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v925, splat64(v87 as u64), splat64(v148 as u64), splat64(v151 as u64), splat64(v154 as u64), splat64(v157 as u64), v169, splat64(v160 as u64), splat64(v163 as u64), v918, v164, v166);
																v930 = ceq_r(v929, splat(4294967295u32 as u32));
																v931 = v930;
																v932 = bic_r(v925, v931);
																v933 = any(&v932);
																if v933 {
																	v936 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v932, splat64(v148 as u64), splat64(v157 as u64), splat64(v160 as u64), v918, v164);
																	v938 = bsl_r(v932, cne_r(v936, splat(v840 as u32)), v930);
																	v941 = v938;
																	break 'b130;
																} else {
																	v941 = v930;
																	break 'b130;
																}
															}
															'b146: {
																v942 = v941;
																v943 = bic_r(v925, v942);
																v944 = any(&v943);
																if v944 {
																	v946 = (words1(v929)[first(&v943)] as u32);
																	v947 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v943, v163, v946);
																	v949 = bsl_r(v943, splat(if ((v947 == 0u32)) { u32::MAX } else { 0 }), v941);
																	v952 = v949;
																	break 'b146;
																} else {
																	v952 = v941;
																	break 'b146;
																}
															}
															'b166: {
																v953 = v952;
																v954 = and_r(v925, v953);
																v955 = bic_r(v925, v954);
																v956 = bic_r(v955, v273);
																v957 = any(&v956);
																if v957 {
																	v962 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v929), splat(3u32 as u32))));
																	{ let i = words1(v962); stj_u32(v956, v919, |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v967 = cne_r(v919, splat(268435455u32 as u32));
																	v968 = and_r(v956, v967);
																	v969 = any(&v968);
																	if v969 {
																		v977 = (words1(v929)[first(&v968)] as u32);
																		v978 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v968, v163, v977);
																		v980 = bsl_r(v968, add_r(v919, splat(v978 as u32)), v919);
																		v981 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v968, v163, v977);
																		v984 = bsl_w(v968, add64(v920, splat64(((v981 as u64)) as u64)), v920);
																		(v972, v973) = (v980, v984);
																		break 'b166;
																	} else {
																		(v972, v973) = (v919, v920);
																		break 'b166;
																	}
																} else {
																	(v972, v973) = (v919, v920);
																	break 'b166;
																}
															}
															v974 = bic_r(v925, v273);
															v975 = any(&v974);
															if v975 {
																v988 = bsl_r(v974, add_r(v918, splat(1u32 as u32)), v918);
																(v917, v918, v919, v920) = (v974, v988, v972, v973);
																continue 'l83;
															} else {
																(v914, v915) = (v911, v973);
																break 'b84;
															}
														} else {
															(v914, v915) = (v911, v920);
															break 'b84;
														}
													} else {
														(v914, v915) = (v911, v920);
														break 'b84;
													}
												}
											} else {
												(v914, v915) = (v841, v842);
												break 'b84;
											}
										}
										if v275 {
											v991 = v840.wrapping_add(1u32);
											if v275 {
												if ((v991 < 8u32)) {
													(v840, v841, v842) = (v991, v914, v915);
													continue 'l47;
												} else {
													v844 = v915;
													break 'b48;
												}
											} else {
												v844 = v915;
												break 'b48;
											}
										} else {
											v844 = v915;
											break 'b48;
										}
									}
								}
							} else {
								v844 = splat64(0u64 as u64);
								break 'b48;
							}
						}
						if v275 {
							(v1001, v1002, v1003, v1004, v1005) = (v274, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v206 as u32));
							'l60: loop {
								'b79: {
									v1006 = any(&v1001);
									if v1006 {
										v1011 = clt_r(v1002, splat(v168 as u32));
										v1012 = and_r(v1001, v1011);
										v1013 = any(&v1012);
										if v1013 {
											'b99: {
												v1016 = (words1(v1002)[first(&v1012)] as u32);
												v1017 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1012, v148, v157, v160, v1016, v164, v166);
												v1018 = (v1017 == 4294967295u32);
												if v1018 {
													v1026 = splat(if v1018 { u32::MAX } else { 0 });
													break 'b99;
												} else {
													v1022 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1012, v148, v157, v160, v1016, v164);
													v1024 = bsl_r(v1012, ceq_r(v1022, R([vdupq_n_u32(0); 1])), splat(if v1018 { u32::MAX } else { 0 }));
													v1026 = v1024;
													break 'b99;
												}
											}
											'b124: {
												v1027 = v1026;
												v1028 = and_r(v1012, v1027);
												v1029 = bic_r(v1012, v1028);
												v1030 = bic_r(v1029, v273);
												v1031 = any(&v1030);
												if v1031 {
													v1034 = (((v160.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v1035 = bsl_r(v1030, splat(v1034 as u32), v1003);
													v1040 = bsl_r(v1030, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1035, v1002), splat(3u32 as u32)))), v1004);
													v1042 = add64(splat64(v160 as u64), cat_w(v1040, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v1040); stj_u32(v1030, orr_r(splat(1610612736u32 as u32), v1005), |j| ((0u64.wrapping_add((v160 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v1046 = bsl_r(v1030, add_r(v1005, splat(1u32 as u32)), v1005);
													(v1049, v1050, v1051) = (v1035, v1040, v1046);
													break 'b124;
												} else {
													(v1049, v1050, v1051) = (v1003, v1004, v1005);
													break 'b124;
												}
											}
											v1052 = bic_r(v1012, v273);
											v1053 = any(&v1052);
											if v1053 {
												v1056 = bsl_r(v1052, add_r(v1002, splat(1u32 as u32)), v1002);
												(v1001, v1002, v1003, v1004, v1005) = (v1052, v1056, v1049, v1050, v1051);
												continue 'l60;
											} else {
												v1008 = v1051;
												break 'b79;
											}
										} else {
											v1008 = v1005;
											break 'b79;
										}
									} else {
										v1008 = v1005;
										break 'b79;
									}
								}
								if v275 {
									'b114: {
										(((v256.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1008)[last(&v274)] as u32));
										if v275 {
											(v1063, v1064, v1065, v1066, v1067) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v844);
											'l113: loop {
												(v1073, v1074, v1075) = (v274, splat(0u32 as u32), splat(0u32 as u32));
												'l125: loop {
													'b142: {
														v1076 = any(&v1073);
														if v1076 {
															v1087 = clt_r(v1074, splat(v168 as u32));
															v1088 = and_r(v1073, v1087);
															v1089 = any(&v1088);
															if v1089 {
																'b157: {
																	v1092 = (words1(v1074)[first(&v1088)] as u32);
																	v1093 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1088, v148, v157, v160, v1092, v164, v166);
																	v1094 = (v1093 == v1063);
																	if v1094 {
																		v1097 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1088, v148, v157, v160, v1092, v164);
																		v1099 = bsl_r(v1088, ceq_r(v1097, R([vdupq_n_u32(0); 1])), splat(if v1094 { u32::MAX } else { 0 }));
																		v1102 = v1099;
																		break 'b157;
																	} else {
																		v1102 = splat(if v1094 { u32::MAX } else { 0 });
																		break 'b157;
																	}
																}
																v1103 = v1102;
																v1104 = and_r(v1088, v1103);
																v1106 = bsl_r(v1104, add_r(v1075, splat(1u32 as u32)), v1075);
																v1107 = bic_r(v1088, v273);
																v1108 = any(&v1107);
																if v1108 {
																	v1111 = bsl_r(v1107, add_r(v1074, splat(1u32 as u32)), v1074);
																	(v1073, v1074, v1075) = (v1107, v1111, v1106);
																	continue 'l125;
																} else {
																	v1078 = v1106;
																	break 'b142;
																}
															} else {
																v1078 = v1075;
																break 'b142;
															}
														} else {
															v1078 = v1075;
															break 'b142;
														}
													}
													'b159: {
														v1080 = ceq_r(v1078, splat(0u32 as u32));
														v1081 = and_r(v274, v1080);
														v1082 = bic_r(v274, v1081);
														v1083 = bic_r(v1082, v273);
														v1084 = any(&v1083);
														if v1084 {
															v1118 = (((v101.wrapping_add((((5u32.wrapping_add(v1063) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, v87, v1118);
															v1120 = (words1(v1078)[first(&v1083)] as u32);
															v1121 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1083, splat64(v1119 as u64), v1120);
															v1123 = ceq_r(v1121, splat(4294967295u32 as u32));
															v1124 = and_r(v1083, v1123);
															v1125 = bic_r(v1083, v1123);
															v1127 = bsl_r(v1125, v1121, bsl_r(v1124, splat(268435455u32 as u32), v1064));
															(v1135, v1136, v1137, v1138, v1139, v1140) = (v1083, splat(0u32 as u32), v1065, v1066, v1127, v1067);
															'l158: loop {
																v1141 = any(&v1135);
																if v1141 {
																	v1144 = clt_r(v1136, splat(v168 as u32));
																	v1145 = and_r(v1135, v1144);
																	v1146 = any(&v1145);
																	if v1146 {
																		'b199: {
																			v1149 = (words1(v1136)[first(&v1145)] as u32);
																			v1150 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1145, v148, v157, v160, v1149, v164, v166);
																			v1151 = (v1150 != v1063);
																			if v1151 {
																				v1158 = splat(if v1151 { u32::MAX } else { 0 });
																				break 'b199;
																			} else {
																				v1155 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1145, v148, v157, v160, v1149, v164);
																				v1156 = bsl_r(v1145, v1155, splat(if v1151 { u32::MAX } else { 0 }));
																				v1158 = v1156;
																				break 'b199;
																			}
																		}
																		'b210: {
																			v1159 = v1158;
																			v1160 = and_r(v1145, v1159);
																			v1161 = bic_r(v1145, v1160);
																			v1162 = bic_r(v1161, v273);
																			v1163 = any(&v1162);
																			if v1163 {
																				v1166 = (((v160.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1167 = bsl_r(v1162, splat(v1166 as u32), v1137);
																				v1172 = bsl_r(v1162, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1167, v1136), splat(3u32 as u32)))), v1138);
																				v1174 = add64(splat64(v160 as u64), cat_w(v1172, R([vdupq_n_u32(0); 1])));
																				{ let i = words1(v1172); stj_u32(v1162, orr_r(splat(1610612736u32 as u32), v1139), |j| ((0u64.wrapping_add((v160 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1178 = cne_r(v1139, splat(268435455u32 as u32));
																				v1179 = and_r(v1162, v1178);
																				v1181 = bsl_r(v1179, add_r(v1139, splat(1u32 as u32)), v1139);
																				v1183 = bsl_w(v1179, add64(v1140, splat64(1u64 as u64)), v1140);
																				(v1186, v1187, v1188, v1189) = (v1167, v1172, v1181, v1183);
																				break 'b210;
																			} else {
																				(v1186, v1187, v1188, v1189) = (v1137, v1138, v1139, v1140);
																				break 'b210;
																			}
																		}
																		v1190 = bic_r(v1145, v273);
																		v1191 = any(&v1190);
																		if v1191 {
																			v1194 = bsl_r(v1190, add_r(v1136, splat(1u32 as u32)), v1136);
																			(v1135, v1136, v1137, v1138, v1139, v1140) = (v1190, v1194, v1186, v1187, v1188, v1189);
																			continue 'l158;
																		} else {
																			(v1130, v1131, v1132, v1133) = (v1127, v1186, v1187, v1189);
																			break 'b159;
																		}
																	} else {
																		(v1130, v1131, v1132, v1133) = (v1127, v1137, v1138, v1140);
																		break 'b159;
																	}
																} else {
																	(v1130, v1131, v1132, v1133) = (v1127, v1137, v1138, v1140);
																	break 'b159;
																}
															}
														} else {
															(v1130, v1131, v1132, v1133) = (v1064, v1065, v1066, v1067);
															break 'b159;
														}
													}
													if v275 {
														v1197 = v1063.wrapping_add(1u32);
														if v275 {
															if ((v1197 < 8u32)) {
																(v1063, v1064, v1065, v1066, v1067) = (v1197, v1130, v1131, v1132, v1133);
																continue 'l113;
															} else {
																v1069 = v1133;
																break 'b114;
															}
														} else {
															v1069 = v1133;
															break 'b114;
														}
													} else {
														v1069 = v1133;
														break 'b114;
													}
												}
											}
										} else {
											v1069 = v844;
											break 'b114;
										}
									}
									if v275 {
										v1205 = v256.wrapping_add(344u64);
										v1206 = (((v1205 as u64)) as *const u64).read_unaligned();
										(((v1205 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1206 as u64), v1069))[last(&v274)] as u64));
										return ;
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
		} else {
			return ;
		}
	}
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9e1fa7a1ee8326c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v145: u32;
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
								v145 = i872216a27d00f737(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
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

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9e94bc8ac51a168(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v11: R<1>;
	let mut v21: i64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: u64;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: u32;
	let mut v109: u32;
	let mut v110: i32;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: u64;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	'b3: {
		v1 = k;
		v5 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		v21 = 0i64;
		v25 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v32 = and_r(a1, splat(255u32 as u32));
		v34 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v35 = v27.wrapping_add(324u64);
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v43 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = i1a69be15be16fd54(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v25, v43, v32);
		v45 = add_r(v44, splat(4u32 as u32));
		v48 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v45), 1);
		v49 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v31, v48);
		v50 = add_r(v44, splat(12u32 as u32));
		v52 = add64(splat64(v25 as u64), cat_w(v50, R([vdupq_n_u32(0); 1])));
		v53 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v1, v50), 1);
		v57 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
		v58 = and_r(v1, v57);
		v59 = bic_r(v1, v57);
		v60 = any(&v58);
		if v60 {
			v63 = id687ab86a2f283ec(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v58, v31, a0.wrapping_add(208u64), v49);
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(v5 as u32);
			break 'b3;
		}
	}
	'b6: {
		v67 = bsl_r(v59, splat(4294967295u32 as u32), v66);
		v69 = cne_r(v67, splat(4294967295u32 as u32));
		v70 = and_r(v1, v69);
		v71 = any(&v70);
		if v71 {
			v73 = a0.wrapping_add(208u64);
			v74 = fla(cx.fp as u64 + 16896, 48);
			cpy(at((cx.fp as u64 + 16896), iota(0), 48), [(v73 as u64); 16], &v70, 48);
			v76 = ld_u64(((cx.fp as u64 + 16896)) as *const u8, iota(0), 48);
			v77 = fla(cx.fp as u64 + 16920, 48);
			v78 = ld_u32(((cx.fp as u64 + 16920)) as *const u8, iota(0), 48);
			v83 = lda_u32(add64(v76, mul64(cat_w(add_r(v78, v67), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
			v84 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v70, a0, v83);
			v85 = add_r(splat(4u32 as u32), v32);
			v86 = (((v35 as u64)) as *const u32).read_unaligned();
			v90 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v86.wrapping_mul(v29) as u32), v85)));
			v93 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v70, v90), 1);
			v94 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v70, v84, v93, v34);
			(v97, v98) = (v70, v94);
			break 'b6;
		} else {
			(v97, v98) = (v11, splat64(v21 as u64));
			break 'b6;
		}
	}
	'b11: {
		v99 = bic_r(v1, v97);
		v100 = any(&v99);
		if v100 {
			'b12: {
				v102 = (((v35 as u64)) as *const u32).read_unaligned();
				v109 = (((v27.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v102.wrapping_mul(v29).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v110 = (v109 as i32);
				v111 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v99, v50), 1);
				v114 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v115 = v114;
				v116 = and_r(v99, v115);
				v117 = any(&v116);
				if v117 {
					v122 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v116, v50), 1);
					v126 = bsl_r(v116, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v122.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v114);
					v129 = v126;
					break 'b12;
				} else {
					v129 = v114;
					break 'b12;
				}
			}
			'b15: {
				v130 = v129;
				v131 = and_r(v99, v130);
				v133 = bsl_r(v131, splat(v110.wrapping_neg() as u32), splat(v110 as u32));
				v134 = add_r(splat(4u32 as u32), v32);
				v135 = (((v35 as u64)) as *const u32).read_unaligned();
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v135.wrapping_mul(v29) as u32), v134)));
				v142 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v99, v139), 1);
				v143 = a0.wrapping_add(208u64);
				v144 = i28f469c7d0362712(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v99, v31, v143, v49);
				v146 = cne_r(and_r(v142, splat(2147483648u32 as u32)), splat(0u32 as u32));
				v149 = and_r(v146, cne_r(v144, splat(4294967295u32 as u32)));
				v150 = and_r(v99, v149);
				v151 = any(&v150);
				if v151 {
					v153 = i36deb95b7157b0dd(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v150, a0, v143, v144, v142, v34);
					v154 = bsl_w(v150, v153, v98);
					v155 = orr_r(v97, v150);
					(v158, v159) = (v155, v154);
					break 'b15;
				} else {
					(v158, v159) = (v97, v98);
					break 'b15;
				}
			}
			v160 = bic_r(v99, v158);
			v161 = any(&v160);
			if v161 {
				v163 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v160, v50), 1);
				v166 = i15ee4eb8baefc9e6(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v160, a0, v49, and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v133);
				v167 = i2f5cbe21c0b3ab61(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v160, a0, v31, v49, v166, v142, v34);
				v168 = bsl_w(v160, v167, v159);
				v120 = v168;
				break 'b11;
			} else {
				v120 = v159;
				break 'b11;
			}
		} else {
			v120 = v98;
			break 'b11;
		}
	}
	return v120;
}

/// `src_written`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9f04f01bdb36707(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica018d7162989e00(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64 + 3584);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v18 as u64) as *mut u8, 472); }
		v20 = (cx.fp as u64 + 3804);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(splat(v21 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v24 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a3));
		v26 = add64(splat64(v15 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = cge_r(v22, splat(v27 as u32));
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 20224, 472);
			cpy(at((cx.fp as u64 + 20224), iota(0), 472), [(v18 as u64); 16], &v30, 472);
			v35 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, splat64(a0 as u64), v33, v22);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = v18.wrapping_add(232u64);
			v50 = (((v20 as u64)) as *const u32).read_unaligned();
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(splat(v50 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = v18.wrapping_add(56u64);
			v53 = cat_w(v22, R([vdupq_n_u32(0); 1]));
			v55 = add64(splat64(v52 as u64), mul64(v53, splat64(32u64 as u64)));
			v56 = v18.wrapping_add(16u64);
			v59 = ld_u32((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v46, v22), 4);
			v60 = i6a9e6fa15f7de9f0(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, splat64(v49 as u64), v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	{ let i = words1(v24); stj_u64(v1, v64, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wv_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica315a7f24145a6a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = idf8fc0a686255874(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = idf8fc0a686255874(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v20 = add_r(a5, splat(12u32 as u32));
		v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v20), 1);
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

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica366b24740fcfbf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28416, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			ie41ace405800b064(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			ie9601eca27612266(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	'b9: {
		cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v3, 104);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v69 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
		v73 = cne_r(v71, splat(0u32 as u32));
		v74 = bic_r(v3, v73);
		v75 = any(&v74);
		if v75 {
			v77 = fla(cx.fp as u64 + 25168, 104);
			v78 = ld_u32(((cx.fp as u64 + 25168)) as *const u8, iota(0), 104);
			v79 = fla(cx.fp as u64 + 25176, 104);
			v80 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v82 = cgt_r(v80, splat(1u32 as u32));
			v83 = and_r(v74, v82);
			v84 = bic_r(v74, v82);
			v85 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v88 = bsl_r(v74, mul_r(v78, bsl_r(v84, splat(1u32 as u32), v85)), splat(0u32 as u32));
			v91 = v88;
			break 'b9;
		} else {
			v91 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v91;
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica906d776e5e9a00(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(204u64 as u64));
			v14 = lda_u32(v13, v0);
			v16 = ceq_r(v14, splat(4294967295u32 as u32));
			v17 = and_r(v0, v16);
			v18 = bic_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v25 = lda_u32(v13, v18);
					v26 = (words1(v25)[first(&v18)] as u32);
					v27 = ie53972107a9c5b5c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v18, a0, v26, 0u32, a1);
					v29 = ceq_r(v27, splat(4294967295u32 as u32));
					v30 = bic_r(v18, v29);
					v31 = any(&v30);
					if v31 {
						v34 = lda_u32(v13, v30);
						v35 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, v34, v27, splat(1u32 as u32));
						v37 = bsl_r(v30, (lo::<1, 2>(v35)), splat(4294967295u32 as u32));
						v40 = v37;
						break 'b8;
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v41 = bsl_r(v18, v40, splat(4294967295u32 as u32));
				v23 = v41;
				break 'b5;
			} else {
				v23 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v21 = i1d2d2018c2b90315(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wv_xfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab3a5b1ce6991b3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v38: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v21 = false;
	v23 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v25 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v27, v28, v29, v30, v31, v32, v33) = (v2, splat(0u32 as u32), splat(v9 as u32), splat(v9 as u32), splat(if v21 { u32::MAX } else { 0 }), v10, splat(if v21 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v27);
			if v34 {
				v41 = add_r(a1, splat(8u32 as u32));
				v44 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v27, v41), 1);
				v45 = bsl_r(v27, v44, v29);
				v47 = clt_r(v28, v45);
				v48 = and_r(v27, v47);
				v49 = any(&v48);
				if v49 {
					'b9: {
						v56 = bsl_r(v48, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v28)))), v30);
						v58 = add64(splat64(v23 as u64), cat_w(v56, R([vdupq_n_u32(0); 1])));
						v59 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v48, v56), 1);
						v61 = ceq_r(v59, splat(3u32 as u32));
						v62 = and_r(v48, v61);
						v63 = bic_r(v48, v61);
						v64 = any(&v62);
						if v64 {
							v67 = i2f5cbe21c0b3ab61(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v62, a0, v25, a2, a3, a4, v28);
							v68 = add_r(v56, splat(4u32 as u32));
							v71 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v62, v68), 1);
							v74 = i2f5cbe21c0b3ab61(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v62, a0, v25, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v71.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v76 = ne64(v67, v74);
							v77 = and_r(v62, v76);
							v78 = bsl_r(v77, splat(if false { u32::MAX } else { 0 }), v31);
							v79 = orr_r(v32, v77);
							(v82, v83) = (v78, v79);
							break 'b9;
						} else {
							(v82, v83) = (v31, v32);
							break 'b9;
						}
					}
					'b14: {
						v84 = any(&v63);
						if v84 {
							'b15: {
								v86 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v63, v56), 1);
								v87 = ceq_r(v86, splat(2u32 as u32));
								v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
								v92 = bsl_r(v63, orr_r(v89, ceq_r(v86, splat(5u32 as u32))), v33);
								v93 = v92;
								v94 = and_r(v63, v93);
								v95 = any(&v94);
								if v95 {
									v104 = i2f5cbe21c0b3ab61(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v25, a2, a3, a4, v28);
									v105 = i4ba54637342c9d44(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v56);
									v107 = bsl_r(v94, ne64(v104, v105), v92);
									v110 = v107;
									break 'b15;
								} else {
									v110 = v92;
									break 'b15;
								}
							}
							v111 = v110;
							v112 = and_r(v63, v111);
							v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v82);
							v114 = orr_r(v83, v112);
							(v98, v99, v100) = (v114, v113, v92);
							break 'b14;
						} else {
							(v98, v99, v100) = (v83, v82, v33);
							break 'b14;
						}
					}
					v101 = bic_r(v48, v98);
					v102 = any(&v101);
					if v102 {
						v117 = bsl_r(v101, add_r(v28, splat(1u32 as u32)), v28);
						(v27, v28, v29, v30, v31, v32, v33) = (v101, v117, v45, v56, v99, v98, v100);
						continue 'l1;
					} else {
						(v36, v37) = (v98, v99);
						break 'b6;
					}
				} else {
					(v36, v37) = (v32, v31);
					break 'b6;
				}
			} else {
				(v36, v37) = (v32, v31);
				break 'b6;
			}
		}
		v38 = bic_r(v2, v36);
		return bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
	}
}

