//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia02f7133ba5fe2f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v123: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v156: R<1>;
	let mut v161: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v214: R<1>;
	v7 = k;
	v36 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 38912);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			v111 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v112 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v98, v54, splat(v111 as u32));
			(v115, v116, v117, v118, v119, v120) = (v98, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32), splat(v36 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v121 = any(&v115);
					if v121 {
						v126 = lda_u32(add64(v112, splat64(320u64 as u64)), v115);
						v127 = bsl_r(v115, v126, v117);
						v129 = clt_r(v116, v127);
						v130 = and_r(v115, v129);
						v131 = any(&v130);
						if v131 {
							v135 = lda_u32(add64(v112, splat64(324u64 as u64)), v130);
							v136 = bsl_r(v130, v135, v118);
							v141 = bsl_r(v130, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v136, v116), splat(3u32 as u32)))), v119);
							v144 = lda_u32(add64(v112, cat_w(v141, R([vdupq_n_u32(0); 1]))), v130);
							v147 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v144.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
							v148 = and_r(v130, v147);
							v150 = bsl_r(v148, add_r(v120, splat(1u32 as u32)), v120);
							v151 = bic_r(v130, v97);
							v152 = any(&v151);
							if v152 {
								v156 = bsl_r(v151, add_r(v116, splat(1u32 as u32)), v116);
								(v115, v116, v117, v118, v119, v120) = (v151, v156, v127, v136, v141, v150);
								continue 'l11;
							} else {
								v123 = v150;
								break 'b16;
							}
						} else {
							v123 = v120;
							break 'b16;
						}
					} else {
						v123 = v120;
						break 'b16;
					}
				}
				(v159, v160) = (v98, splat(16u32 as u32));
				'l19: loop {
					'b24: {
						v161 = any(&v159);
						if v161 {
							v176 = clt_r(v160, mul_r(splat(2u32 as u32), v123));
							v177 = and_r(v159, v176);
							v178 = any(&v177);
							if v178 {
								v182 = bsl_r(v177, mul_r(v160, splat(2u32 as u32)), v160);
								v183 = bic_r(v177, v97);
								(v159, v160) = (v183, v182);
								continue 'l19;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					v166 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v98, v76, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v160)), R([vdupq_n_u32(0); 1])));
					v168 = ceq_r(v166, R([vdupq_n_u32(0); 1]));
					v169 = and_r(v98, v168);
					v170 = orr_r(v97, v169);
					v171 = bic_r(v98, v170);
					v172 = any(&v171);
					if v172 {
						v187 = (((v68.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v188 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v171, v54, splat(v187 as u32));
						sta_u32(add64(v188, splat64(320u64 as u64)), v171, v160);
						(v193, v194) = (v171, splat(0u32 as u32));
						'l27: loop {
							v195 = any(&v193);
							if v195 {
								v199 = clt_r(v194, mul_r(splat(4u32 as u32), v160));
								v200 = and_r(v193, v199);
								v201 = any(&v200);
								if v201 {
									sta_u32(add64(v188, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v194)), R([vdupq_n_u32(0); 1]))), v200, splat(0u32 as u32));
									v209 = bic_r(v200, v170);
									v210 = any(&v209);
									if v210 {
										v214 = bsl_r(v209, add_r(v194, splat(1u32 as u32)), v194);
										(v193, v194) = (v209, v214);
										continue 'l27;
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
		} else {
			return ;
		}
	}
}

/// `k0_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia03237dc9aaa6c7f(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v120: R<1>;
	v1 = k;
	v24 = (l64(a0)[first(&v1)] as u64);
	v26 = eq64(a0, splat64(v24 as u64));
	v27 = bic_r(v1, v26);
	v28 = any(&v27);
	if v28 {
		'b7: {
			v31 = cne_r(lda_u8(add64(a0, splat64(128u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v32 = v31;
			v33 = and_r(v1, v32);
			v34 = add64(a0, splat64(32u64 as u64));
			v35 = (a1 as u64);
			v36 = v35.wrapping_mul(4u64);
			v37 = add64(v34, splat64(v36 as u64));
			v38 = lda_u32(v37, v33);
			v41 = and_r(v31, cne_r(v38, splat(4294967295u32 as u32)));
			v42 = and_r(v1, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v47 = fla(cx.fp as u64 + 3328, 32);
					zro(at((cx.fp as u64 + 3328), iota(0), 32), &v42, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v50 = fla(cx.fp as u64 + 3332, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3332)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v52 = fla(cx.fp as u64 + 3336, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(6u32 as u32), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v54 = fla(cx.fp as u64 + 3340, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3340)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v56 = fla(cx.fp as u64 + 3344, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3344)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v58 = fla(cx.fp as u64 + 3348, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(3u32 as u32), |j| (((cx.fp as u64 + 3348)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v60 = fla(cx.fp as u64 + 3352, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3352)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v62 = fla(cx.fp as u64 + 3356, 32);
					{ let i = words1(iota(0)); stj_u32(v42, splat(2u32 as u32), |j| (((cx.fp as u64 + 3356)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v65 = ld_u32(((cx.fp as u64 + 3328).wrapping_add((v36 as u64))) as *const u8, iota(0), 32);
					v66 = add64(a0, splat64(64u64 as u64));
					v68 = add64(v66, splat64(v35.wrapping_mul(8u64) as u64));
					v69 = lda_u64(v68, v42);
					v70 = lda_u32(v37, v42);
					ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v69, v70, splat(0u32 as u32), a2);
					v72 = lda_u64(v68, v42);
					v73 = lda_u32(v37, v42);
					ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, v72, v73, splat(1u32 as u32), a3);
					v76 = cgt_r(v65, splat(2u32 as u32));
					v77 = and_r(v42, v76);
					v78 = any(&v77);
					if v78 {
						v86 = lda_u64(v68, v77);
						v87 = lda_u32(v37, v77);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v77, v86, v87, splat(2u32 as u32), a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					v92 = cgt_r(v65, splat(3u32 as u32));
					v93 = and_r(v42, v92);
					v94 = any(&v93);
					if v94 {
						v96 = lda_u64(v68, v93);
						v97 = lda_u32(v37, v93);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v96, v97, splat(3u32 as u32), splat64(a5 as u64));
						v99 = lda_u64(v68, v93);
						v100 = lda_u32(v37, v93);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v99, v100, splat(4u32 as u32), a6);
						v102 = lda_u64(v68, v93);
						v103 = lda_u32(v37, v93);
						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v93, v102, v103, splat(5u32 as u32), a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v107 = lda_u64(v68, v42);
				v108 = lda_u32(v37, v42);
				v110 = lda_u32(add64(a0, splat64(132u64 as u64)), v42);
				v112 = lda_u64(add64(v107, splat64(600u64 as u64)), v42);
				sta_u32(add64(v107, add64(v112, cat_w(mul_r(splat(4u32 as u32), v108), R([vdupq_n_u32(0); 1])))), v42, v110);
				i2e943ea70600fb8e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v42, v107, v108, v110);
				v120 = lda_u32(v37, v42);
				sta_u32(v37, v42, add_r(v120, splat(1u32 as u32)));
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v81 = add64(a0, splat64(v36 as u64));
		v82 = lda_u32(v81, v1);
		sta_u32(v81, v1, add_r(v82, splat(1u32 as u32)));
		return ;
	} else {
		i32b8d4e040b60c5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v24, a1, a2, a3, a4, a5, a6, a7);
		return ;
	}
}

/// `xctx`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia05d0c2d0e14138e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	v2 = k;
	v15 = fla(cx.fp as u64 + 18688, 280);
	v16 = lda_u64(a0, v2);
	{ let i = words1(iota(0)); stj_u64(v2, v16, |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 18696, 280);
	{ let i = words1(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64 + 18696)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v20 = fla(cx.fp as u64 + 18704, 280);
	v22 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v22, |j| (((cx.fp as u64 + 18704)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 18708, 280);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v26, |j| (((cx.fp as u64 + 18708)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v28 = fla(cx.fp as u64 + 18712, 280);
	v30 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, sub_r(v30, splat(1u32 as u32)), |j| (((cx.fp as u64 + 18712)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 18716, 280);
	v35 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v35, |j| (((cx.fp as u64 + 18716)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 18720, 280);
	v38 = lda_u32(a1, v2);
	{ let i = words1(iota(0)); stj_u32(v2, v38, |j| (((cx.fp as u64 + 18720)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 18724, 280);
	v42 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v43 = add_r(v42, splat(112u32 as u32));
	v46 = cat_w(and_r(v43, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v49 = lda_u32(add64(a2, cat_w(v43, R([vdupq_n_u32(0); 1]))), v2);
	{ let i = words1(iota(0)); stj_u32(v2, (lo::<1, 2>(add64(v46, mul64(sx64(v49), splat64((8i64 as i64) as u64))))), |j| (((cx.fp as u64 + 18724)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v55 = add64(v15, splat64(40u64 as u64));
	cpy(at((cx.fp as u64 + 18688).wrapping_add(40u64), iota(0), 280), l64(add64(a1, splat64(232u64 as u64))), &v2, 240);
	v58 = fla(cx.fp as u64 + 27648, 280);
	cpy(at((cx.fp as u64 + 27648), iota(0), 280), at((cx.fp as u64 + 18688), iota(0), 280), &v2, 280);
	return ;
}

/// `semi_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia06493ec15f9a52d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: bool, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u32;
	let mut v63: i32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v79: u32;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v103: R<1>;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v140: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v138: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v19 = (l64(a0)[first(&v0)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = (l64(a4)[first(&v0)] as u64);
		v25 = eq64(a4, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b8: {
				v30 = (cx.fp as u64 + 6656);
				v31 = (cx.fp as u64 + 9984);
				core::ptr::write_bytes((v31 as u64) as *mut u8, 0, 8);
				v33 = (((a1 as u64)) as *const u64).read_unaligned();
				(((v31 as u64)) as *mut u32).write_unaligned(((v33 as u32)));
				v36 = (cx.fp as u64 + 9988);
				v38 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
				v41 = (cx.fp as u64 + 10240);
				{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v41 as u64) as *mut u8, 8); }
				v43 = (cx.fp as u64 + 6912);
				{ let f = [(v41 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v43 as u64) as *mut u8, 8); }
				{ let f = [(v43 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 8); }
				v46 = (cx.fp as u64 + 7168);
				core::ptr::write_bytes((v31 as u64) as *mut u8, 0, 8);
				v49 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				(((v31 as u64)) as *mut u32).write_unaligned(((v49 as u32)));
				v53 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				(((v36 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
				{ let f = [(v31 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v41 as u64) as *mut u8, 8); }
				v57 = (cx.fp as u64 + 7424);
				{ let f = [(v41 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v57 as u64) as *mut u8, 8); }
				{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v46 as u64) as *mut u8, 8); }
				v61 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v63 = (((v61 != 0u32)) as i32);
				v64 = (((v30 as u64)) as *const u32).read_unaligned();
				v65 = ic4775f6a8ec07e4e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v64 as u32), a3);
				v66 = (cx.fp as u64 + 6660);
				v67 = (((v66 as u64)) as *const u32).read_unaligned();
				v68 = ic4775f6a8ec07e4e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v67 as u32), a3);
				v71 = and_r(v65, ceq_r(v68, R([vdupq_n_u32(0); 1])));
				v72 = and_r(v0, v71);
				v73 = any(&v72);
				if v73 {
					'b9: {
						v79 = (((v30 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v72, splat(v79 as u32));
						v81 = (!a2);
						if v81 {
							v103 = splat(if v81 { u32::MAX } else { 0 });
							break 'b9;
						} else {
							v90 = (((v46 as u64)) as *const u32).read_unaligned();
							v92 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v93 = (((v30 as u64)) as *const u32).read_unaligned();
							v95 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v96 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v72, a0, splat(v93 as u32), a3, splat(v95 as u32));
							v97 = i133ac533de29481a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v72, a0, v90, v92, v96);
							v101 = bsl_r(v72, cne_r(and_r(cne_r(v97, splat(4294967295u32 as u32)), splat(1)), splat(v63 as u32)), splat(if v81 { u32::MAX } else { 0 }));
							v103 = v101;
							break 'b9;
						}
					}
					v104 = v103;
					v105 = bic_r(v72, v104);
					v106 = bsl_r(v105, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
					(v84, v85) = (v72, v106);
					break 'b8;
				} else {
					(v84, v85) = (v6, splat(v16 as u32));
					break 'b8;
				}
			}
			v86 = bic_r(v0, v84);
			v87 = any(&v86);
			if v87 {
				'b16: {
					v108 = ceq_r(v65, R([vdupq_n_u32(0); 1]));
					v110 = and_r(v68, v108);
					v111 = and_r(v86, v110);
					v112 = any(&v111);
					if v112 {
						'b17: {
							v115 = (((v66 as u64)) as *const u32).read_unaligned();
							sta_u32(a4, v111, splat(v115 as u32));
							v117 = (!a2);
							if v117 {
								v140 = splat(if v117 { u32::MAX } else { 0 });
								break 'b17;
							} else {
								v126 = (cx.fp as u64 + 7172);
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								v129 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v130 = (((v66 as u64)) as *const u32).read_unaligned();
								v132 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v133 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v111, a0, splat(v130 as u32), a3, splat(v132 as u32));
								v134 = i133ac533de29481a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v111, a0, v127, v129, v133);
								v138 = bsl_r(v111, cne_r(and_r(cne_r(v134, splat(4294967295u32 as u32)), splat(1)), splat(v63 as u32)), splat(if v117 { u32::MAX } else { 0 }));
								v140 = v138;
								break 'b17;
							}
						}
						v141 = v140;
						v142 = bic_r(v111, v141);
						v144 = bsl_r(v111, bsl_r(v142, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v85);
						v145 = orr_r(v84, v111);
						(v120, v121) = (v145, v144);
						break 'b16;
					} else {
						(v120, v121) = (v84, v85);
						break 'b16;
					}
				}
				v122 = bic_r(v86, v120);
				v123 = any(&v122);
				if v123 {
					v149 = orr_r(v108, splat(if ((!a2)) { u32::MAX } else { 0 }));
					v150 = and_r(v122, v149);
					v151 = bsl_r(v150, splat((0i64 as i32) as u32), v121);
					v152 = orr_r(v120, v150);
					v153 = bic_r(v122, v152);
					v154 = any(&v153);
					if v154 {
						v157 = (((v66 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v153, splat(v157 as u32));
						v159 = (((v66 as u64)) as *const u32).read_unaligned();
						v161 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v162 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v153, a0, splat(v159 as u32), a3, splat(v161 as u32));
						v163 = (((v46 as u64)) as *const u32).read_unaligned();
						v164 = a1.wrapping_add(44u64);
						v165 = (((v164 as u64)) as *const u32).read_unaligned();
						v166 = i133ac533de29481a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v153, a0, v163, v165, v162);
						v168 = and_r(cne_r(v166, splat(4294967295u32 as u32)), splat(1));
						v169 = (cx.fp as u64 + 7172);
						v170 = (((v169 as u64)) as *const u32).read_unaligned();
						v171 = (((v164 as u64)) as *const u32).read_unaligned();
						v172 = i133ac533de29481a(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v153, a0, v170, v171, v162);
						v174 = and_r(cne_r(v172, splat(4294967295u32 as u32)), splat(1));
						v176 = ceq_r(v174, v168);
						v177 = and_r(v153, v176);
						v178 = bsl_r(v177, splat((0i64 as i32) as u32), v151);
						v179 = orr_r(v152, v177);
						v180 = bic_r(v153, v179);
						v182 = cne_r(v174, splat(v63 as u32));
						v183 = bic_r(v180, v182);
						v185 = bsl_r(v180, bsl_r(v183, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v178);
						v77 = v185;
						break 'b5;
					} else {
						v77 = v151;
						break 'b5;
					}
				} else {
					v77 = v121;
					break 'b5;
				}
			} else {
				v77 = v85;
				break 'b5;
			}
		} else {
			v75 = id75f39497967d1f8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v19, a1, a2, a3, v23);
			v77 = v75;
			break 'b5;
		}
	}
	return v77;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia06d5adaf587c08c(cx: Cx) {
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
	i35540c6e7cbacaa2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia084945861aa8f83(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0869937e60829e7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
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
	let mut v33: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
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
				v31 = ib7a3dd19b60b1911(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
				v33 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
				v40 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v42 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v40.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = any(&v44);
				if v45 {
					v51 = i0ba82dfc0a0b17f6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v44, a0, a1, a2, a3, a4);
					v53 = bsl_r(v44, ceq_r(v51, splat(4294967295u32 as u32)), v42);
					v56 = v53;
					break 'b6;
				} else {
					v56 = v42;
					break 'b6;
				}
			}
			v57 = v56;
			v58 = bic_r(v1, v57);
			v60 = orr_r(v31, bsl_r(v58, splat(0u32 as u32), splat(2147483648u32 as u32)));
			v49 = v60;
			break 'b5;
		} else {
			v47 = i7a7ee1c2f6d8198f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `sk_few_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0a41ecb1aae32ea(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: i64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v37: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v24: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v87: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v13 = 0i64;
	(v15, v16, v17, v18, v19) = (v2, splat(0u32 as u32), v7, splat64(v13 as u64), splat64(v13 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v15);
			if v20 {
				v28 = cat_w(v16, R([vdupq_n_u32(0); 1]));
				v30 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v32 = lt64(v28, splat64(v30 as u64));
				v33 = and_r(v15, v32);
				v34 = any(&v33);
				if v34 {
					'b11: {
						v37 = a0.wrapping_add(1360u64);
						v40 = add64(splat64(v37 as u64), mul64(cat_w(v16, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
						v42 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v33, v16), 16);
						v44 = ne64(v42, a1);
						v45 = and_r(v33, v44);
						v46 = bic_r(v33, v45);
						v47 = bic_r(v46, v17);
						v48 = any(&v47);
						if v48 {
							v51 = add64(v40, splat64(8u64 as u64));
							v52 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v47, v16), 16);
							v54 = ge64s(splat64((0i64 as i64) as u64), v52);
							v55 = and_r(v47, v54);
							v57 = bsl_w(v55, splat64((((-1i64 as i32) as i64)) as u64), v18);
							v58 = orr_r(v17, v55);
							v59 = bic_r(v47, v45);
							v60 = bic_r(v59, v58);
							v61 = any(&v60);
							if v61 {
								v70 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v60, v16), 16);
								v73 = lt64s(splat64((0i64 as i64) as u64), sub64(v70, splat64(a2 as u64)));
								v74 = and_r(v60, v73);
								v75 = bic_r(v60, v73);
								v76 = ld_u64(base_on(&v74, 0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)), ix_on(v74, v16), 16);
								v79 = bsl_w(v75, splat64((0i64 as i64) as u64), bsl_w(v74, sub64(v76, splat64(a2 as u64)), v19));
								{ let i = words1(v16); stj_u64(v60, v79, |j| ((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
								v81 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v60, v16), 16);
								v82 = bsl_w(v60, v81, v57);
								v83 = orr_r(v58, v60);
								(v64, v65, v66) = (v83, v82, v79);
								break 'b11;
							} else {
								(v64, v65, v66) = (v58, v57, v19);
								break 'b11;
							}
						} else {
							(v64, v65, v66) = (v17, v18, v19);
							break 'b11;
						}
					}
					v67 = bic_r(v33, v64);
					v68 = any(&v67);
					if v68 {
						v87 = bsl_r(v67, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18, v19) = (v67, v87, v64, v65, v66);
						continue 'l1;
					} else {
						(v22, v23) = (v64, v65);
						break 'b6;
					}
				} else {
					(v22, v23) = (v17, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v17, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v2, v22);
		return bsl_w(v24, splat64((((-1i64 as i32) as i64)) as u64), v23);
	}
}

/// `ch_rules`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0c9f3f5d1e7244f(cx: Cx, k: R<1>, a0: u64, a1: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: R<1>;
	'b3: {
		v0 = k;
		v6 = (((a1 as u64)) as *const u64).read_unaligned();
		v7 = (v6 == 18446744073709551615u64);
		if v7 {
			v12 = 4294967295u32;
			break 'b3;
		} else {
			v10 = (v6 as u32);
			v12 = v10;
			break 'b3;
		}
	}
	'b6: {
		if ((v12 == 4294967295u32)) {
			v17 = splat(0u32 as u32);
			break 'b6;
		} else {
			'b9: {
				if v7 {
					v22 = 4294967295u32;
					break 'b9;
				} else {
					v20 = (v6 as u32);
					v22 = v20;
					break 'b9;
				}
			}
			v23 = i0338160e60b595f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, splat(v22 as u32));
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0cb666a2c1cbc2f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i6d148941a3fec92c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = i6d148941a3fec92c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	{ let i = words1(v12); stj_u32(v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0e9564bb30b8db1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v69: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v137: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v126: R<1>;
	let mut v151: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v166: bool;
	let mut v122: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v220: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v223: R<2>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v214: R<1>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v210: R<1>;
	let mut v255: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v274: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v297: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v19 = 0i64;
		v20 = 0i32;
		v22 = (l64(a0)[first(&v3)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = (l64(a1)[first(&v3)] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v3)] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45, v46, v47, v48) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v10, splat(if v18 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, a5);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							(v64, v65, v66, v67, v68) = (v58, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v45, v46);
							'l10: loop {
								'b18: {
									v69 = any(&v64);
									if v69 {
										v83 = clt_r(v65, splat(4u32 as u32));
										v84 = and_r(v64, v83);
										v85 = any(&v84);
										if v85 {
											'b28: {
												v88 = v66;
												v89 = and_r(v84, v88);
												v90 = any(&v89);
												if v90 {
													v94 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v44));
													v95 = mul_r(splat(8u32 as u32), v65);
													v99 = lda_u64(add64(a1, cat_w(add_r(v94, v95), R([vdupq_n_u32(0); 1]))), v89);
													v101 = bsl_w(v89, v99, v67);
													v107 = lda_u64(add64(a1, cat_w(add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v95), R([vdupq_n_u32(0); 1]))), v89);
													v109 = bsl_w(v89, v107, v68);
													v111 = bsl_r(v89, eq64(v101, v109), v66);
													(v114, v115, v116) = (v111, v101, v109);
													break 'b28;
												} else {
													(v114, v115, v116) = (v66, v67, v68);
													break 'b28;
												}
											}
											v117 = bsl_r(v84, v114, v66);
											v118 = bic_r(v84, v47);
											v119 = any(&v118);
											if v119 {
												v122 = bsl_r(v118, add_r(v65, splat(1u32 as u32)), v65);
												(v64, v65, v66, v67, v68) = (v118, v122, v117, v115, v116);
												continue 'l10;
											} else {
												(v71, v72, v73) = (v117, v115, v116);
												break 'b18;
											}
										} else {
											(v71, v72, v73) = (v66, v67, v68);
											break 'b18;
										}
									} else {
										(v71, v72, v73) = (v66, v67, v68);
										break 'b18;
									}
								}
								v74 = bic_r(v58, v47);
								v75 = v71;
								v76 = and_r(v74, v75);
								v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v48);
								v78 = orr_r(v47, v76);
								v79 = bic_r(v58, v78);
								v80 = any(&v79);
								if v80 {
									v126 = bsl_r(v79, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47, v48) = (v79, v126, v72, v73, v78, v77);
									continue 'l3;
								} else {
									(v51, v52) = (v78, v77);
									break 'b9;
								}
							}
						} else {
							(v51, v52) = (v47, v48);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v48);
						break 'b9;
					}
				}
				v53 = bic_r(v3, v51);
				v54 = any(&v53);
				if v54 {
					(v131, v132, v133, v134, v135, v136) = (v53, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v51, v52);
					'l15: loop {
						'b27: {
							v137 = any(&v131);
							if v137 {
								v145 = clt_r(v132, a3);
								v146 = and_r(v131, v145);
								v147 = any(&v146);
								if v147 {
									v151 = lda_u64(add64(a2, splat64(600u64 as u64)), v146);
									v157 = lda_u32(add64(a2, add64(v151, cat_w(mul_r(splat(4u32 as u32), v132), R([vdupq_n_u32(0); 1])))), v146);
									v158 = bsl_r(v146, v157, v133);
									v159 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v158.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									(v162, v163, v164, v165) = (v146, splat(0u32 as u32), v159, v134);
									'l29: loop {
										'b40: {
											v166 = any(&v162);
											if v166 {
												v179 = clt_r(v163, splat(4u32 as u32));
												v180 = and_r(v162, v179);
												v181 = any(&v180);
												if v181 {
													'b49: {
														v184 = v164;
														v185 = and_r(v180, v184);
														v186 = any(&v185);
														if v186 {
															v189 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v185, a2, v132, v163);
															v191 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
															v196 = lda_u64(add64(a1, cat_w(add_r(v191, mul_r(splat(8u32 as u32), v163)), R([vdupq_n_u32(0); 1]))), v185);
															v198 = bsl_w(v185, v196, v165);
															v200 = bsl_r(v185, eq64(v189, v198), v164);
															(v203, v204) = (v200, v198);
															break 'b49;
														} else {
															(v203, v204) = (v164, v165);
															break 'b49;
														}
													}
													v205 = bsl_r(v180, v203, v164);
													v206 = bic_r(v180, v135);
													v207 = any(&v206);
													if v207 {
														v210 = bsl_r(v206, add_r(v163, splat(1u32 as u32)), v163);
														(v162, v163, v164, v165) = (v206, v210, v205, v204);
														continue 'l29;
													} else {
														(v168, v169) = (v205, v204);
														break 'b40;
													}
												} else {
													(v168, v169) = (v164, v165);
													break 'b40;
												}
											} else {
												(v168, v169) = (v164, v165);
												break 'b40;
											}
										}
										v170 = bic_r(v146, v135);
										v171 = v168;
										v172 = and_r(v170, v171);
										v173 = bsl_r(v172, splat(if false { u32::MAX } else { 0 }), v136);
										v174 = orr_r(v135, v172);
										v175 = bic_r(v146, v174);
										v176 = any(&v175);
										if v176 {
											v214 = bsl_r(v175, add_r(v132, splat(1u32 as u32)), v132);
											(v131, v132, v133, v134, v135, v136) = (v175, v214, v158, v169, v174, v173);
											continue 'l15;
										} else {
											(v139, v140) = (v174, v173);
											break 'b27;
										}
									}
								} else {
									(v139, v140) = (v135, v136);
									break 'b27;
								}
							} else {
								(v139, v140) = (v135, v136);
								break 'b27;
							}
						}
						v141 = bic_r(v53, v139);
						v142 = any(&v141);
						if v142 {
							if ((a4 == 4294967295u32)) {
								v220 = bsl_r(v141, splat(if true { u32::MAX } else { 0 }), v140);
								v41 = v220;
								break 'b4;
							} else {
								if v142 {
									'b50: {
										v223 = fla(cx.fp as u64 + 6912, 352);
										v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
										v229 = lda_u64(add64(a1, cat_w(add_r(v225, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v141);
										v230 = v229;
										v231 = fla(cx.fp as u64 + 18176, 352);
										v232 = (l64(a0)[first(&v141)] as u64);
										v234 = eq64(a0, splat64(v232 as u64));
										v235 = bic_r(v141, v234);
										v236 = any(&v235);
										if v236 {
											iba0d62aab31416f9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, a0, splat(a4 as u32), 0u32, v230);
											v240 = fla(cx.fp as u64 + 59904, 352);
											cpy(at((cx.fp as u64 + 18176), iota(0), 352), at((cx.fp as u64 + 59904), iota(0), 352), &v141, 352);
											break 'b50;
										} else {
											icc5e465b57c84824(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, v232, splat(a4 as u32), 0u32, v230);
											v244 = fla(cx.fp as u64 + 59904, 352);
											cpy(at((cx.fp as u64 + 18176), iota(0), 352), at((cx.fp as u64 + 59904), iota(0), 352), &v141, 352);
											break 'b50;
										}
									}
									cpy(at((cx.fp as u64 + 6912), iota(0), 352), at((cx.fp as u64 + 18176), iota(0), 352), &v141, 352);
									v248 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, v223);
									(v250, v251, v252, v253, v254) = (v141, v248, splat64(v19 as u64), v139, v140);
									'l53: loop {
										'b58: {
											v255 = any(&v250);
											if v255 {
												v263 = cne_r(v251, splat(4294967295u32 as u32));
												v264 = and_r(v250, v263);
												v265 = any(&v264);
												if v265 {
													(v270, v271, v272, v273) = (v264, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v252);
													'l59: loop {
														'b64: {
															v274 = any(&v270);
															if v274 {
																v287 = clt_r(v271, splat(4u32 as u32));
																v288 = and_r(v270, v287);
																v289 = any(&v288);
																if v289 {
																	'b69: {
																		v292 = v272;
																		v293 = and_r(v288, v292);
																		v294 = any(&v293);
																		if v294 {
																			v297 = i6f074e3eb75b3a4b(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v293, a0, splat(a4 as u32), v251, v271);
																			v302 = lda_u64(add64(a1, cat_w(add_r(v225, mul_r(splat(8u32 as u32), v271)), R([vdupq_n_u32(0); 1]))), v293);
																			v304 = bsl_w(v293, v302, v273);
																			v306 = bsl_r(v293, eq64(v297, v304), v272);
																			(v309, v310) = (v306, v304);
																			break 'b69;
																		} else {
																			(v309, v310) = (v272, v273);
																			break 'b69;
																		}
																	}
																	v311 = bsl_r(v288, v309, v272);
																	v312 = bic_r(v288, v253);
																	v313 = any(&v312);
																	if v313 {
																		v316 = bsl_r(v312, add_r(v271, splat(1u32 as u32)), v271);
																		(v270, v271, v272, v273) = (v312, v316, v311, v310);
																		continue 'l59;
																	} else {
																		(v276, v277) = (v311, v310);
																		break 'b64;
																	}
																} else {
																	(v276, v277) = (v272, v273);
																	break 'b64;
																}
															} else {
																(v276, v277) = (v272, v273);
																break 'b64;
															}
														}
														v278 = bic_r(v264, v253);
														v279 = v276;
														v280 = and_r(v278, v279);
														v281 = bsl_r(v280, splat(if false { u32::MAX } else { 0 }), v254);
														v282 = orr_r(v253, v280);
														v283 = bic_r(v264, v282);
														v284 = any(&v283);
														if v284 {
															v319 = idec78b0c4bfa0e25(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v283, v223);
															v320 = bsl_r(v283, v319, v251);
															(v250, v251, v252, v253, v254) = (v283, v320, v277, v282, v281);
															continue 'l53;
														} else {
															(v257, v258) = (v282, v281);
															break 'b58;
														}
													}
												} else {
													(v257, v258) = (v253, v254);
													break 'b58;
												}
											} else {
												(v257, v258) = (v253, v254);
												break 'b58;
											}
										}
										v259 = bic_r(v141, v257);
										v260 = bsl_r(v259, splat(if true { u32::MAX } else { 0 }), v258);
										v41 = v260;
										break 'b4;
									}
								} else {
									v41 = v140;
									break 'b4;
								}
							}
						} else {
							v41 = v140;
							break 'b4;
						}
					}
				} else {
					v41 = v52;
					break 'b4;
				}
			}
		} else {
			v39 = i7ff12f71f2783c5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, v31, a3, a4, a5);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `scan_marked`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0f8c016edf85735(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v20 = bsl_r(v16, sub_r(a3, v12), a3);
			v23 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-1))))));
			v24 = and_r(v20, splat(1));
			v26 = add_r(v23, mul_r(splat(4u32 as u32), v24));
			v29 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v26), 1);
			v31 = ceq_r(v24, splat(1u32 as u32));
			v32 = bic_r(v16, v31);
			v33 = ceq_r(v29, splat(4294967295u32 as u32));
			v34 = and_r(v33, splat(1));
			v40 = bsl_r(v16, cne_r(bsl_r(v32, and_r(orr_r(v33, ceq_r(v29, splat(4294967294u32 as u32))), splat(1)), v34), R([vdupq_n_u32(0); 1])), splat(if true { u32::MAX } else { 0 }));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v43;
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1055afcd35358b1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = iac8f9307f064de7f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i52fb688ab0f84e24(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i0b8a26019a6a6173(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia11bc9965156e1fa(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v2, splat(a1 as u32), splat(a2 as u32), v6, splat(1u32 as u32));
			'l3: loop {
				v27 = any(&v22);
				if v27 {
					v30 = cne_r(v23, splat(4294967295u32 as u32));
					v31 = and_r(v22, v30);
					v32 = any(&v31);
					if v32 {
						v35 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, v23);
						v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v31);
						v39 = lda_u32(add64(v35, splat64(364u64 as u64)), v31);
						v40 = add_r(v37, v39);
						v43 = cle_r(v24, R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-1)))));
						v44 = and_r(v31, v43);
						v45 = orr_r(v25, v44);
						v46 = bic_r(v31, v45);
						v47 = any(&v46);
						if v47 {
							'b13: {
								v51 = bsl_r(v46, add_r(v24, v40), v24);
								v53 = bsl_r(v46, add_r(v26, splat(1u32 as u32)), v26);
								v54 = fla(cx.fp as u64 + 7424, 80);
								v55 = (l64(a0)[first(&v46)] as u64);
								v57 = eq64(a0, splat64(v55 as u64));
								v58 = bic_r(v46, v57);
								v59 = any(&v58);
								if v59 {
									ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, v23);
									v63 = fla(cx.fp as u64 + 19456, 80);
									cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v46, 80);
									break 'b13;
								} else {
									i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, v55, v23);
									v67 = fla(cx.fp as u64 + 19456, 80);
									cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v46, 80);
									break 'b13;
								}
							}
							v71 = ld_u32(((cx.fp as u64 + 7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v72 = bsl_r(v46, v71, v23);
							(v22, v23, v24, v25, v26) = (v46, v72, v51, v45, v53);
							continue 'l3;
						} else {
							(v22, v23, v24, v25, v26) = (v46, v23, v24, v45, v26);
							continue 'l3;
						}
					} else {
						v20 = v26;
						break 'b4;
					}
				} else {
					v20 = v26;
					break 'b4;
				}
			}
		} else {
			v18 = i9e2f1c83e1485f89(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `merge_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia14432e1abe9c1a9(cx: Cx) {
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
	ie33ac3eee93a7d72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1497447d3e3c71a(cx: Cx) {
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
	i295079c0bedd6496(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1546f9eb8072ab7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i809e981c7b1bab35(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ic70510adbca0ceec(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `cands_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1a1181b98480438(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = fla(cx.fp as u64 + 5888, 24);
	v8 = lda_u32(a1, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 5892, 24);
	v11 = add64(a1, splat64(4u64 as u64));
	v12 = lda_u32(v11, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v12, |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = lda_u32(a1, v0);
	v16 = i7210e2bd56db7272(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v15);
	{ let i = words1(iota(0)); stj_u32(v0, v16, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 5900, 24);
	v19 = lda_u32(v11, v0);
	v20 = i7210e2bd56db7272(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, v20, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = lda_u32(v11, v0);
	(v24, v25, v26) = (v0, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v45 = cne_r(v25, splat(4294967295u32 as u32));
				v46 = v45;
				v47 = and_r(v24, v46);
				v48 = lda_u32(a1, v47);
				v51 = and_r(v45, cne_r(v25, v48));
				v52 = and_r(v24, v51);
				v53 = any(&v52);
				if v53 {
					'b11: {
						v56 = fla(cx.fp as u64 + 7168, 80);
						v57 = fla(cx.fp as u64 + 9728, 80);
						v58 = (l64(a0)[first(&v52)] as u64);
						v60 = eq64(a0, splat64(v58 as u64));
						v61 = bic_r(v52, v60);
						v62 = any(&v61);
						if v62 {
							ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v25);
							v66 = fla(cx.fp as u64 + 22016, 80);
							cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v52, 80);
							break 'b11;
						} else {
							i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v58, v25);
							v70 = fla(cx.fp as u64 + 22016, 80);
							cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v52, 80);
							break 'b11;
						}
					}
					cpy(at((cx.fp as u64 + 7168), iota(0), 80), at((cx.fp as u64 + 9728), iota(0), 80), &v52, 80);
					v74 = id92c7b386e27ac47(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v56);
					v76 = bsl_r(v52, add_r(v26, v74), v26);
					v77 = fla(cx.fp as u64 + 7220, 80);
					v78 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v79 = bsl_r(v52, v78, v25);
					(v24, v25, v26) = (v52, v79, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v29 = fla(cx.fp as u64 + 5908, 24);
			v30 = lda_u32(a1, v0);
			v31 = ceq_r(v30, splat(4294967295u32 as u32));
			v32 = v31;
			v33 = bic_r(v0, v32);
			v34 = lda_u32(a1, v33);
			{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v31, cne_r(v25, v34)), splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v38 = fla(cx.fp as u64 + 5904, 24);
			v39 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v40);
			v43 = any(&v41);
			if v43 {
				v81 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v82 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v84 = cgt_r(v81, v82);
				v85 = and_r(v41, v84);
				v86 = bic_r(v41, v84);
				v87 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v88 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v89 = bsl_r(v86, v88, v87);
				v92 = v89;
				break 'b12;
			} else {
				v92 = splat(v4 as u32);
				break 'b12;
			}
		}
		v93 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v94 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v42, add_r(sub_r(v93, v94), v26), v92), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 12288, 24);
		cpy(at((cx.fp as u64 + 12288), iota(0), 24), at((cx.fp as u64 + 5888), iota(0), 24), &v0, 24);
		return ;
	}
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia22107bad17b6b28(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i71777ad525ea7a0b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, splat64(a0 as u64), v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2646ed4b60e25e8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v7 = 0i64;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(176u64 as u64));
				v17 = lda_u64(v16, v1);
				v20 = lda_u32(add64(v17, cat_w(a1, R([vdupq_n_u32(0); 1]))), v1);
				v22 = ceq_r(v20, splat(2u32 as u32));
				v23 = and_r(v1, v22);
				v24 = bic_r(v1, v22);
				v25 = any(&v23);
				if v25 {
					v31 = lda_u64(v16, v23);
					v35 = lda_u32(add64(v31, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v23);
					v36 = i55a9bbc3e4c1f784(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = any(&v24);
			if v40 {
				v42 = lda_u64(v16, v24);
				v46 = lda_u32(add64(v42, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v47 = cat_w(v46, R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v42, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
				v56 = bsl_w(v24, orr_r(v47, shl64(cat_w(v51, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v39);
				v29 = v56;
				break 'b5;
			} else {
				v29 = v39;
				break 'b5;
			}
		} else {
			v27 = ib30b85a766872a79(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `ow_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2764402c051937f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a2)[first(&v0)] as u64);
		v15 = eq64(a2, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				v28 = any(&v25);
				if v28 {
					v31 = clt_r(v26, a3);
					v32 = and_r(v25, v31);
					v33 = any(&v32);
					if v33 {
						v36 = lda_u64(a0, v32);
						v40 = lda_u32(add64(a2, mul64(cat_w(v26, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v32);
						v41 = i8dedc117221443aa(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, a0, a1, v40);
						v43 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, v36, 0u32, v27, v41);
						v44 = bsl_w(v32, v43, v27);
						if v33 {
							v48 = bsl_r(v32, add_r(v26, splat(1u32 as u32)), v26);
							(v25, v26, v27) = (v32, v48, v44);
							continue 'l3;
						} else {
							v23 = v44;
							break 'b4;
						}
					} else {
						v23 = v27;
						break 'b4;
					}
				} else {
					v23 = v27;
					break 'b4;
				}
			}
		} else {
			v21 = ie330b43602fe9592(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, v13, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2b0ad445d601eab(cx: Cx) {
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
	i5ef92cc1d8a720cd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `drop_parts_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2bf5139e878a81e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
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
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_len`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia30808b8d9a55259(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = v15;
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v16);
			v20 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v22 = lda_u32(add64(v20, splat64(4u64 as u64)), v17);
			v23 = any(&v18);
			if v23 {
				v29 = lda_u64(a0, v18);
				v31 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
				v36 = lda_u32(add64(v29, cat_w(add_r(add_r(v31, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
				v37 = bsl_r(v18, v36, v22);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia3086a9a48583325(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = ib9a3c590507591ff(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i42bdd344dfca4562(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia316f4387b7e08b3(cx: Cx) {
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
	ic745a645cc04e81e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia31befaf92bbd0f3(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v35: u32;
	let mut v33: u32;
	let mut v37: u64;
	let mut v43: u32;
	let mut v41: u32;
	let mut v45: u64;
	let mut v51: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v59: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v67: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v75: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v83: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v91: u32;
	let mut v89: u32;
	let mut v93: u64;
	'b3: {
		v0 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v27 = (cx.fp as u64 + 7680);
		{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v27 as u64) as *mut u8, 176); }
		v29 = (cx.fp as u64 + 7856);
		if ((v12 == 18446744073709551615u64)) {
			v35 = 4294967295u32;
			break 'b3;
		} else {
			v33 = (v12 as u32);
			v35 = v33;
			break 'b3;
		}
	}
	'b6: {
		(((v29 as u64)) as *mut u32).write_unaligned(v35);
		v37 = (cx.fp as u64 + 7860);
		if ((v14 == 18446744073709551615u64)) {
			v43 = 4294967295u32;
			break 'b6;
		} else {
			v41 = (v14 as u32);
			v43 = v41;
			break 'b6;
		}
	}
	'b9: {
		(((v37 as u64)) as *mut u32).write_unaligned(v43);
		v45 = (cx.fp as u64 + 7864);
		if ((v16 == 18446744073709551615u64)) {
			v51 = 4294967295u32;
			break 'b9;
		} else {
			v49 = (v16 as u32);
			v51 = v49;
			break 'b9;
		}
	}
	'b12: {
		(((v45 as u64)) as *mut u32).write_unaligned(v51);
		v53 = (cx.fp as u64 + 7868);
		if ((v18 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b12;
		} else {
			v57 = (v18 as u32);
			v59 = v57;
			break 'b12;
		}
	}
	'b15: {
		(((v53 as u64)) as *mut u32).write_unaligned(v59);
		v61 = (cx.fp as u64 + 7872);
		if ((v20 == 18446744073709551615u64)) {
			v67 = 4294967295u32;
			break 'b15;
		} else {
			v65 = (v20 as u32);
			v67 = v65;
			break 'b15;
		}
	}
	'b18: {
		(((v61 as u64)) as *mut u32).write_unaligned(v67);
		v69 = (cx.fp as u64 + 7876);
		if ((v22 == 18446744073709551615u64)) {
			v75 = 4294967295u32;
			break 'b18;
		} else {
			v73 = (v22 as u32);
			v75 = v73;
			break 'b18;
		}
	}
	'b21: {
		(((v69 as u64)) as *mut u32).write_unaligned(v75);
		v77 = (cx.fp as u64 + 7880);
		if ((v24 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v24 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		(((v77 as u64)) as *mut u32).write_unaligned(v83);
		v85 = (cx.fp as u64 + 7884);
		if ((v26 == 18446744073709551615u64)) {
			v91 = 4294967295u32;
			break 'b24;
		} else {
			v89 = (v26 as u32);
			v91 = v89;
			break 'b24;
		}
	}
	(((v85 as u64)) as *mut u32).write_unaligned(v91);
	v93 = (cx.fp as u64 + 14336);
	{ let f = [(v27 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v93 as u64) as *mut u8, 208); }
	return ;
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia35a2c361fba6ff6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i90dbcd89446953e5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v17 = ceq_r(cne_r(and_r(v14, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = add64(a0, splat64(8u64 as u64));
				v27 = lda_u64(v26, v19);
				v28 = add64(a0, splat64(32u64 as u64));
				v29 = lda_u64(v26, v19);
				v30 = i81898b8dcb96403a(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v19, v27, v28, v29, a1);
				v32 = bsl_r(v19, ceq_r(v30, splat(4294967295u32 as u32)), v17);
				v24 = v32;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = i8acc2ba85f73d388(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `ord_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia35c59efc77474bb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v56: u32;
	let mut v58: bool;
	let mut v121: u32;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v118: R<2>;
	v2 = k;
	v8 = 0u32;
	v20 = (cx.fp as u64 + 6144);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v20 as u64) as *mut u8, 16); }
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v23 as u32));
	v25 = fla(cx.fp as u64 + 6912, 144);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = fla(cx.fp as u64 + 11520, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v27 as u32));
	v30 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v33 = fla(cx.fp as u64 + 7008, 144);
	v34 = (cx.fp as u64 + 6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v35 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	(v38, v39) = (0u32, v8);
	'l1: loop {
		'b6: {
			v40 = add64(v25, splat64(80u64 as u64));
			v42 = ((v38 as u64)).wrapping_mul(4u64);
			v43 = add64(v40, splat64(v42 as u64));
			v44 = (((v34 as u64)) as *const u32).read_unaligned();
			v46 = splat(if ((v38 < v44)) { u32::MAX } else { 0 });
			v47 = and_r(v2, v46);
			v48 = bic_r(v2, v46);
			v49 = (((base_on(&v47, (v20 as u64)) as u64)) as *const u64).read_unaligned();
			v56 = if any(&v48) { 0u32 } else { (if any(&v47) { ((((v49.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32)) } else { v39 }) };
			{ let i = words1(iota(0)); stj_u32(v2, splat(v56 as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v58 = any(&v2);
			if v58 {
				v121 = v38.wrapping_add(1u32);
				if v58 {
					if ((v121 < 4u32)) {
						(v38, v39) = (v121, v56);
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
		v60 = fla(cx.fp as u64 + 7016, 144);
		v61 = (cx.fp as u64 + 6156);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v62 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 7048, 144);
		v65 = (((v61 as u64)) as *const u32).read_unaligned();
		v66 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v68 = fla(cx.fp as u64 + 19552, 104);
		v69 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v70 = add64(v66, splat64(80u64 as u64));
		v71 = (l64(v24)[first(&v2)] as u64);
		v72 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v73 = i8909b5d76a2025e5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v71, splat(v65 as u32), v72, v70);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v73, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v76 = fla(cx.fp as u64 + 7020, 144);
		v77 = fla(cx.fp as u64 + 6960, 144);
		v78 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v79 = fla(cx.fp as u64 + 6956, 144);
		v80 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v78, v80), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v83 = fla(cx.fp as u64 + 7024, 144);
		v84 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v84, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v89 = fla(cx.fp as u64 + 7028, 144);
		v91 = lda_u64(add64(v24, splat64(352u64 as u64)), v2);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(384u32 as u32), (lo::<1, 2>(v91))), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v95 = fla(cx.fp as u64 + 7032, 144);
		v96 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v96, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 7036, 144);
		v100 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v101 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v103 = add_r(mul_r(splat(4u32 as u32), v101), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v100, and_r(v103, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v108 = fla(cx.fp as u64 + 7040, 144);
		v109 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v110 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v109, mul_r(splat(8u32 as u32), v110)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v114 = fla(cx.fp as u64 + 7044, 144);
		v115 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v115, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v118 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia38147d1f8cba307(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: u32;
	let mut v44: u32;
	let mut v41: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v42: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v80: R<1>;
	v0 = k;
	v6 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
	v22 = i7c85f44953c445eb(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v0, v19);
	(v24, v25, v26, v27) = (v0, splat(0u32 as u32), splat(v6 as u32), v8);
	'l1: loop {
		v28 = any(&v24);
		if v28 {
			v31 = clt_r(v25, splat(v22 as u32));
			v32 = and_r(v24, v31);
			v33 = any(&v32);
			if v33 {
				'b10: {
					v38 = v21.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v33 {
						if ((1u32 < v38)) {
							v41 = 1u32;
							'l11: loop {
								v42 = v41.wrapping_mul(2u32);
								if v33 {
									if ((v42 < v38)) {
										v41 = v42;
										continue 'l11;
									} else {
										v44 = v42;
										break 'b10;
									}
								} else {
									v44 = v42;
									break 'b10;
								}
							}
						} else {
							v44 = 1u32;
							break 'b10;
						}
					} else {
						v44 = 1u32;
						break 'b10;
					}
				}
				'b16: {
					v45 = bsl_r(v32, splat(v44 as u32), v26);
					v46 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v32, a3, 1u32, splat(64u32 as u32), splat(64u32 as u32));
					v48 = i51aac000fef2f7d1(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v32, a3, 1u32, mul_r(splat(8u32 as u32), v45), splat(64u32 as u32));
					v49 = ceq_r(v46, splat(4294967295u32 as u32));
					v52 = orr_r(v49, ceq_r(v48, splat(4294967295u32 as u32)));
					v53 = and_r(v32, v52);
					v54 = orr_r(v27, v53);
					v55 = bic_r(v32, v54);
					v56 = any(&v55);
					if v56 {
						i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, a1, v46, v48, v45, 8u32);
						v69 = i5aaf7d4d2e2e9a25(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v55, v19, v25);
						v71 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v69));
						v73 = add64(splat64(a1 as u64), cat_w(v71, R([vdupq_n_u32(0); 1])));
						{ let i = words1(v71); stj_u64(v55, cat_w(v46, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b16;
					} else {
						break 'b16;
					}
				}
				if v56 {
					v80 = bsl_r(v55, add_r(v25, splat(1u32 as u32)), v25);
					(v24, v25, v26, v27) = (v55, v80, v45, v54);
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

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia38a6ca9f0df4b75(cx: Cx) {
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
	i0afba490adb3a227(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

