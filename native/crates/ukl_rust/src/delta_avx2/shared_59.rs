//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_page_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccaa42c337303e52(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<1, 2>(v44);
			v62 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			{ let i = words1(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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

/// `wv_xvalue`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccb8c3cf2e991ee2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v14: u32;
	let mut v15: i64;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = 0i64;
		v26 = (l64(a0)[first(&v1) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v32 = and_r(a1, splat(255u32 as u32));
				v34 = and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v38 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(253u32 as u32));
				v39 = and_r(v1, v38);
				v40 = any(&v39);
				if v40 {
					v47 = lda_u64(add64(a0, splat64(232u64 as u64)), v39);
					v48 = add64(a0, splat64(192u64 as u64));
					v49 = lda_u64(v48, v39);
					v50 = lda_u64(v48, v39);
					v52 = lda_u32(add64(a0, splat64(200u64 as u64)), v39);
					v53 = add_r(splat(4u32 as u32), v32);
					v55 = lda_u32(add64(v50, splat64(324u64 as u64)), v39);
					v62 = lda_u32(add64(v49, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v55, v52), v53))), R([vdupq_n_u32(0); 1]))), v39);
					v67 = lda_u64(add64(v47, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v62)), R([vdupq_n_u32(0); 1]))), v39);
					v68 = v67;
					(v71, v72) = (v39, v68);
					break 'b6;
				} else {
					(v71, v72) = (v4, splat64(v15 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v1, v71);
			v74 = any(&v73);
			if v74 {
				'b11: {
					v76 = add64(a0, splat64(176u64 as u64));
					v77 = lda_u64(v76, v73);
					v78 = add64(a0, splat64(192u64 as u64));
					v79 = lda_u64(v78, v73);
					v80 = lda_u64(v78, v73);
					v81 = add64(a0, splat64(200u64 as u64));
					v82 = lda_u32(v81, v73);
					v84 = lda_u32(add64(v80, splat64(324u64 as u64)), v73);
					v91 = lda_u32(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v84, v82), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v73);
					v92 = i8fdd5096abb6bd3a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v73, v77, v91, v32);
					v93 = add64(a0, splat64(184u64 as u64));
					v94 = lda_u64(v93, v73);
					v95 = lda_u64(v76, v73);
					v99 = lda_u32(add64(v95, cat_w(add_r(v92, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
					v100 = i48f87df6c69c9240(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v73, v94, v99);
					v101 = lda_u64(v76, v73);
					v103 = cat_w(add_r(v92, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v105 = lda_u32(add64(v101, v103), v73);
					v109 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v105.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v110 = and_r(v73, v109);
					v111 = bic_r(v73, v109);
					v112 = any(&v110);
					if v112 {
						v115 = lda_u64(v93, v110);
						v117 = i5c1d47763806c5bd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v110, v115, add64(a0, splat64(208u64 as u64)), v100);
						v120 = v117;
						break 'b11;
					} else {
						v120 = splat(v14 as u32);
						break 'b11;
					}
				}
				'b14: {
					v121 = bsl_r(v111, splat(4294967295u32 as u32), v120);
					v123 = cne_r(v121, splat(4294967295u32 as u32));
					v124 = and_r(v73, v123);
					v125 = any(&v124);
					if v125 {
						v127 = add64(a0, splat64(208u64 as u64));
						v128 = fla((cx.fp as u64).wrapping_add(17920), 56);
						cpy(at((cx.fp as u64).wrapping_add(17920), iota(0), 56), l64(v127), &v124, 56);
						v130 = ld_u64(((cx.fp as u64).wrapping_add(17920)) as *const u8, iota(0), 56);
						v131 = fla((cx.fp as u64).wrapping_add(17952), 56);
						v132 = ld_u32(((cx.fp as u64).wrapping_add(17952)) as *const u8, iota(0), 56);
						v137 = lda_u32(add64(v130, mul64(cat_w(add_r(v132, v121), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v124);
						v138 = i38b8ab5bd56eb9ae(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, a0, v137);
						v139 = lda_u64(v78, v124);
						v140 = lda_u64(v78, v124);
						v141 = lda_u32(v81, v124);
						v142 = add_r(splat(4u32 as u32), v32);
						v144 = lda_u32(add64(v140, splat64(324u64 as u64)), v124);
						v151 = lda_u32(add64(v139, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v144, v141), v142))), R([vdupq_n_u32(0); 1]))), v124);
						v152 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v124, v138, v151, v34);
						v153 = bsl_w(v124, v152, v72);
						v154 = orr_r(v71, v124);
						(v157, v158) = (v154, v153);
						break 'b14;
					} else {
						(v157, v158) = (v71, v72);
						break 'b14;
					}
				}
				v159 = bic_r(v73, v157);
				v160 = any(&v159);
				if v160 {
					'b19: {
						v162 = lda_u64(v78, v159);
						v163 = lda_u64(v78, v159);
						v164 = lda_u32(v81, v159);
						v166 = lda_u32(add64(v163, splat64(324u64 as u64)), v159);
						v173 = lda_u32(add64(v162, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v166, v164), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v159);
						v174 = v173;
						v175 = lda_u64(v76, v159);
						v177 = lda_u32(add64(v175, v103), v159);
						v180 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
						v181 = v180;
						v182 = and_r(v159, v181);
						v183 = any(&v182);
						if v183 {
							v186 = lda_u64(v76, v182);
							v188 = lda_u32(add64(v186, v103), v182);
							v192 = bsl_r(v182, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), v180);
							v195 = v192;
							break 'b19;
						} else {
							v195 = v180;
							break 'b19;
						}
					}
					'b22: {
						v196 = v195;
						v197 = and_r(v159, v196);
						v199 = bsl_r(v197, sub_r(R([vdupq_n_u32(0); 1]), v174), v174);
						v200 = lda_u64(v78, v159);
						v201 = lda_u64(v78, v159);
						v202 = lda_u32(v81, v159);
						v203 = add_r(splat(4u32 as u32), v32);
						v205 = lda_u32(add64(v201, splat64(324u64 as u64)), v159);
						v212 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v205, v202), v203))), R([vdupq_n_u32(0); 1]))), v159);
						v213 = lda_u64(v93, v159);
						v214 = add64(a0, splat64(208u64 as u64));
						v215 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v159, v213, v214, v100);
						v217 = cne_r(and_r(v212, splat(2147483648u32 as u32)), splat(0u32 as u32));
						v220 = and_r(v217, cne_r(v215, splat(4294967295u32 as u32)));
						v221 = and_r(v159, v220);
						v222 = any(&v221);
						if v222 {
							v224 = i3ca3615b659b9696(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v221, a0, v214, v215, v212, v34);
							v225 = bsl_w(v221, v224, v158);
							v226 = orr_r(v157, v221);
							(v229, v230) = (v226, v225);
							break 'b22;
						} else {
							(v229, v230) = (v157, v158);
							break 'b22;
						}
					}
					v231 = bic_r(v159, v229);
					v232 = any(&v231);
					if v232 {
						v234 = lda_u64(v76, v231);
						v236 = lda_u32(add64(v234, v103), v231);
						v239 = i7a13eec70b188d60(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v231, a0, v100, and_r(R(core::array::from_fn(|r| vshlq_u32(v236.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v199);
						v240 = lda_u64(v93, v231);
						v241 = id1f29938cc1029d9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v231, a0, v240, v100, v239, v212, v34);
						v242 = bsl_w(v231, v241, v230);
						v44 = v242;
						break 'b5;
					} else {
						v44 = v230;
						break 'b5;
					}
				} else {
					v44 = v158;
					break 'b5;
				}
			} else {
				v44 = v72;
				break 'b5;
			}
		} else {
			v42 = i26711d32c332f1f8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v26, a1);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `wv_run_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd0e0b3b41600cea(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v20: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: u32;
	v1 = k;
	v11 = add64(a0, splat64(176u64 as u64));
	v12 = lda_u64(v11, v1);
	v13 = i0a24610eca80795d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v12, a1);
	(v15, v16, v17) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v18 = any(&v15);
			if v18 {
				v22 = lda_u64(v11, v15);
				v26 = lda_u32(add64(v22, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v15);
				v29 = and_r(clt_r(splat(v16 as u32), v26), v17);
				v30 = and_r(v15, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((v16 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v38 = and_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a2, a3, splat(v16 as u32));
							v47 = i4d2bb6507d228133(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v16))) as u32)));
							v49 = bsl_r(v38, eq64(v42, v47), v17);
							v52 = v49;
							break 'b9;
						} else {
							v52 = v17;
							break 'b9;
						}
					}
					if v31 {
						v54 = v16.wrapping_add(1u32);
						(v15, v16, v17) = (v30, v54, v52);
						continue 'l1;
					} else {
						v20 = v52;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `part_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd8e55e5d077a4f5(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	v0 = k;
	v13 = (((a0 as u64)) as *const u64).read_unaligned();
	v15 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v19 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v22 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v19), 1);
	v25 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v28 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v25), 1);
	v30 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v22));
	v33 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v30), 1);
	v35 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v28));
	v38 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v35), 1);
	v39 = sub_r(v38, v33);
	v41 = sub_r(sub_r(v28, v22), v39);
	v42 = sub_r(v22, v33);
	v43 = fla((cx.fp as u64).wrapping_add(3072), 24);
	{ let i = words1(iota(0)); stj_u32(v0, v22, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v28, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v33, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v39, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v41, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v0, v42, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	return ;
}

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdd26598b24cc913(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<1>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: u32;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<1>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: u32;
	let mut v185: u32;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v251: R<1>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v263: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v241: R<1>;
	let mut v274: u32;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(8704);
	v59 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(52736);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words1(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, v58, v128);
				v130 = (cx.fp as u64).wrapping_add(35840);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v137 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 436u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, v83, 2u32, ((v148.wrapping_add(44u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v10);
							if v171 {
								v185 = v163.wrapping_add(1u32);
								if v171 {
									if ((v185 < v84)) {
										(v163, v164) = (v185, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((cx.fp as u64).wrapping_add(22528), 176);
				v175 = fla((cx.fp as u64).wrapping_add(28160), 176);
				ie19a19f0976c2704(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, v58, v134, v137, v84);
				v177 = fla((cx.fp as u64).wrapping_add(48128), 176);
				cpyb((cx.fp as u64).wrapping_add(28160), (cx.fp as u64).wrapping_add(48128), &v10, 176);
				cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(28160), &v10, 176);
				v180 = i9435e59812bd0f4e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, v58, v134, v84);
				if ((0u32 < v180)) {
					(v193, v194) = (0u32, splat(v173 as u32));
					'l29: loop {
						'b36: {
							v195 = add_r(splat(v193 as u32), a30);
							v196 = clt_r(v195, splat(v180 as u32));
							v197 = v196;
							v198 = and_r(v10, v197);
							v199 = any(&v198);
							if v199 {
								'b37: {
									v203 = cne_r(v195, splat(0u32 as u32));
									v204 = v203;
									v205 = and_r(v198, v204);
									v206 = any(&v205);
									if v206 {
										v222 = add64(v174, splat64(8u64 as u64));
										v223 = ld_u64(((cx.fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v224 = add64(v174, splat64(40u64 as u64));
										v225 = ld_u64(((cx.fp as u64).wrapping_add(22528).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v226 = iada155d3822f1a93(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v205, v223, v224, v225, v195);
										v228 = bsl_r(v205, ceq_r(v226, splat(0u32 as u32)), v203);
										v231 = v228;
										break 'b37;
									} else {
										v231 = v203;
										break 'b37;
									}
								}
								'b43: {
									v232 = v231;
									v233 = and_r(v198, v232);
									v234 = any(&v233);
									if v234 {
										v236 = ic33c0990f38c0725(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v233, v174, v195);
										v237 = bsl_r(v233, v236, v231);
										v240 = v237;
										break 'b43;
									} else {
										v240 = v231;
										break 'b43;
									}
								}
								v241 = bsl_r(v198, v240, v196);
								v209 = v241;
								break 'b36;
							} else {
								v209 = v196;
								break 'b36;
							}
						}
						'b42: {
							v210 = fla((cx.fp as u64).wrapping_add(34816), 8);
							v211 = v209;
							v212 = bic_r(v10, v211);
							v213 = bsl_r(v212, splat(0u32 as u32), splat(1u32 as u32));
							v214 = fla((cx.fp as u64).wrapping_add(35072), 8);
							icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, v213, a30, a31, a27);
							v216 = fla((cx.fp as u64).wrapping_add(38912), 8);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(38912), &v10, 8);
							cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35072), &v10, 8);
							v219 = and_r(v10, v211);
							v220 = any(&v219);
							if v220 {
								v243 = (((v144 as u64)) as *const u32).read_unaligned();
								v245 = v148.wrapping_add(36u32.wrapping_mul(v243));
								v246 = ld_u32(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v251 = add_r(splat(v245 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v246)), splat(0u32 as u32))));
								{ let i = words1(v251); stj_u32(v219, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v255 = (((v144 as u64)) as *const u32).read_unaligned();
								v257 = v148.wrapping_add(36u32.wrapping_mul(v255));
								v258 = ld_u32(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 8);
								v263 = add_r(splat(v257 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v194, v258)), splat(1u32 as u32))));
								{ let i = words1(v263); stj_u32(v219, v195, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b42;
							} else {
								break 'b42;
							}
						}
						v269 = fla((cx.fp as u64).wrapping_add(34820), 8);
						v270 = ld_u32(((cx.fp as u64).wrapping_add(34820)) as *const u8, iota(0), 8);
						v271 = add_r(v194, v270);
						v272 = any(&v10);
						if v272 {
							v274 = v193.wrapping_add(a31);
							if v272 {
								if ((v274 < v180)) {
									(v193, v194) = (v274, v271);
									continue 'l29;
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
	}
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdd7767fa969ce6e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v63: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		i80b547134ca60ea2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			v38 = (cx.fp as u64).wrapping_add(39936);
			core::ptr::copy((v11 as u64) as *const u8, (v38 as u64) as *mut u8, 216);
			v40 = (cx.fp as u64).wrapping_add(40120);
			v41 = (((v40 as u64)) as *const u64).read_unaligned();
			v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v43.wrapping_add(8u32);
			v45 = (cx.fp as u64).wrapping_add(25600);
			ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			v47 = (cx.fp as u64).wrapping_add(55808);
			core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 216);
			v49 = (((v45 as u64)) as *const u32).read_unaligned();
			v50 = (cx.fp as u64).wrapping_add(32512);
			ifd950ddf34382993(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 216);
			v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v55 = v49.wrapping_add(v54);
			core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v57 = (((v30 as u64)) as *const u64).read_unaligned();
			v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v60 = v55.wrapping_mul(v59);
			if ((v44 > v60)) {
				v63 = v44;
				break 'b3;
			} else {
				v63 = v60;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice23b7f4a87403b4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: R<1>;
	let mut v166: u32;
	let mut v170: R<1>;
	let mut v172: R<2>;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v11, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v11, v102);
		v104 = bic_r(v11, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = i5fb876f8ac967a10(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v118, v124, v121, v85, v125, 3u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = (((v71.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v148 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v147);
				v149 = (cx.fp as u64).wrapping_add(22528);
				i0ec8fdd2d15a0caa(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v71, v138, v141, 8u32, v143, v145, v148);
				v151 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 56);
				core::ptr::copy((v149 as u64) as *const u8, (v135 as u64) as *mut u8, 56);
				v155 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v156 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v155);
				v158 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v159 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v158);
				v160 = (((v122 as u64)) as *const u32).read_unaligned();
				v161 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v160);
				v162 = (((v136 as u64)) as *const u32).read_unaligned();
				v163 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v162);
				v164 = i6d453237af1121f4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v131, v57, v118, v156, v159, v161, v163, v135, v121, v85, v126, 3u32);
				v166 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v170 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v166 as u32), v85), splat(3u32 as u32))));
				v172 = add64(splat64(v121 as u64), cat_w(v170, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v170); stj_u32(v131, orr_r(splat(805306368u32 as u32), v164), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice2546e6d0f4755f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v396: bool;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v496: R<2>;
	let mut v497: u64;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v504: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v419: R<1>;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v505: R<2>;
	let mut v507: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v431: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: u64;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v243: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v563: R<2>;
	let mut v567: R<2>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v452: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v640: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v578: bool;
	let mut v643: R<2>;
	let mut v644: u64;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v641: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v652: R<2>;
	let mut v656: R<2>;
	let mut v668: bool;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v689: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v326: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v698: R<1>;
	let mut v700: R<1>;
	let mut v703: R<1>;
	let mut v751: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v626: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: bool;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v766: R<2>;
	let mut v767: u64;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v775: R<2>;
	let mut v779: R<2>;
	let mut v787: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v802: bool;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v925: R<1>;
	let mut v926: u32;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v734: R<1>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: u64;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v930: bool;
	let mut v824: R<2>;
	let mut v828: R<2>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v838: u32;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: bool;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v842: bool;
	let mut v951: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v964: R<1>;
	let mut v863: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	let mut v879: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v979: R<1>;
	let mut v981: R<1>;
	let mut v984: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: bool;
	let mut v1005: u32;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v920: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v51 = i48f87df6c69c9240(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v66 = lda_u32(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v95 = i7a13eec70b188d60(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v71, v96, v97, v51);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = ia9b86418792cf798(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v14 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
							v145 = ceq_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v136, v145);
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b33: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = v145;
										v162 = bic_r(v156, v161);
										v163 = any(&v162);
										if v163 {
											'b47: {
												v180 = fla((cx.fp as u64).wrapping_add(43264), 80);
												v181 = (l64(a0)[first(&v162) & 7] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, a0, v144);
													v189 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												} else {
													i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v162, v181, v144);
													v193 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v162, 80);
													break 'b47;
												}
											}
											v197 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v198 = bsl_r(v162, v197, splat(0u32 as u32));
											v166 = v198;
											break 'b33;
										} else {
											v166 = splat(0u32 as u32);
											break 'b33;
										}
									} else {
										v166 = splat(v14 as u32);
										break 'b33;
									}
								}
								'b48: {
									v167 = bsl_r(v157, splat(0u32 as u32), v166);
									v168 = lda_u64(v43, v151);
									v169 = i8fc3346da2c033b7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v168, v97, v51);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v177);
										v214 = bsl_r(v177, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
										v217 = v214;
										break 'b48;
									} else {
										v217 = v175;
										break 'b48;
									}
								}
								'b60: {
									v218 = fla((cx.fp as u64).wrapping_add(12544), 368);
									v219 = fla((cx.fp as u64).wrapping_add(24320), 368);
									v220 = (l64(a0)[first(&v151) & 7] as u64);
									v222 = eq64(a0, splat64(v220 as u64));
									v223 = bic_r(v151, v222);
									v224 = any(&v223);
									if v224 {
										icabf8ff458bd62d3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, a1, v51, v95);
										v227 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									} else {
										icc9fe00e096584f9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v220, a1, v51, v95);
										v231 = fla((cx.fp as u64).wrapping_add(72192), 368);
										cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v151, 368);
										break 'b60;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v151, 368);
								iea935e9e94cf5ffc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, a0, v218, v51, v169);
								v236 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v151, v218);
								(v238, v239, v240, v241, v242) = (v151, v236, v150, splat(0u32 as u32), v149);
								'l66: loop {
									'b83: {
										v243 = any(&v238);
										if v243 {
											v252 = cne_r(v239, splat(4294967295u32 as u32));
											v253 = and_r(v238, v252);
											v254 = any(&v253);
											if v254 {
												'b99: {
													v257 = and_r(v253, v155);
													v258 = any(&v257);
													if v258 {
														'b108: {
															v261 = cge_r(v239, v167);
															v262 = v261;
															v263 = bic_r(v257, v262);
															v264 = any(&v263);
															if v264 {
																v274 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v263, a0, v144, v239);
																v276 = bsl_r(v263, ceq_r(v274, R([vdupq_n_u32(0); 1])), v261);
																v279 = v276;
																break 'b108;
															} else {
																v279 = v261;
																break 'b108;
															}
														}
														v280 = bsl_r(v257, v279, v136);
														v267 = v280;
														break 'b99;
													} else {
														v267 = v136;
														break 'b99;
													}
												}
												'b119: {
													v268 = v267;
													v269 = and_r(v253, v268);
													v270 = bic_r(v253, v269);
													v271 = bic_r(v270, v240);
													v272 = any(&v271);
													if v272 {
														v282 = i879a217c141b2198(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v271, a0, a1, v51, v95, v239);
														v284 = ceq_r(v282, R([vdupq_n_u32(0); 1]));
														v285 = and_r(v271, v284);
														v286 = orr_r(v269, v285);
														v287 = bic_r(v271, v286);
														v288 = bic_r(v287, v240);
														v289 = any(&v288);
														if v289 {
															'b134: {
																v298 = cne_r(v169, splat(4294967295u32 as u32));
																v299 = v298;
																v300 = and_r(v288, v299);
																v301 = any(&v300);
																if v301 {
																	v304 = lda_u64(v43, v300);
																	v305 = i00b0423e9607c02e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v300, a0, v304, v97, v51, v169, v95, v239, v217);
																	v307 = bsl_r(v300, ceq_r(v305, R([vdupq_n_u32(0); 1])), v298);
																	v310 = v307;
																	break 'b134;
																} else {
																	v310 = v298;
																	break 'b134;
																}
															}
															v311 = v310;
															v312 = and_r(v288, v311);
															v313 = orr_r(v286, v312);
															v314 = bic_r(v288, v313);
															v315 = bic_r(v314, v240);
															v316 = any(&v315);
															if v316 {
																v318 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v315, a0, a1, v239, splat((1i64 as i32) as u32), a3, a4, v241);
																v319 = bsl_r(v315, v318, v241);
																if a2 {
																	v322 = bsl_r(v315, v318, v242);
																	v323 = orr_r(v240, v315);
																	(v292, v293, v294) = (v323, v319, v322);
																	break 'b119;
																} else {
																	(v292, v293, v294) = (v240, v319, v242);
																	break 'b119;
																}
															} else {
																(v292, v293, v294) = (v240, v241, v242);
																break 'b119;
															}
														} else {
															(v292, v293, v294) = (v240, v241, v242);
															break 'b119;
														}
													} else {
														(v292, v293, v294) = (v240, v241, v242);
														break 'b119;
													}
												}
												v295 = bic_r(v253, v292);
												v296 = any(&v295);
												if v296 {
													v326 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v295, v218);
													(v238, v239, v240, v241, v242) = (v295, v326, v292, v293, v294);
													continue 'l66;
												} else {
													(v245, v246, v247) = (v292, v293, v294);
													break 'b83;
												}
											} else {
												(v245, v246, v247) = (v240, v241, v242);
												break 'b83;
											}
										} else {
											(v245, v246, v247) = (v240, v241, v242);
											break 'b83;
										}
									}
									v248 = bic_r(v151, v245);
									v249 = any(&v248);
									if v249 {
										'b111: {
											v330 = cne_r(v169, splat(4294967295u32 as u32));
											v331 = and_r(v248, v330);
											v332 = bic_r(v248, v330);
											v333 = any(&v331);
											if v333 {
												v336 = ia9b86418792cf798(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v331, a0, a1, v169, a2, a3, a4, v246);
												v339 = v336;
												break 'b111;
											} else {
												v339 = splat(v14 as u32);
												break 'b111;
											}
										}
										v341 = bsl_r(v248, bsl_r(v332, v246, v339), v247);
										v342 = orr_r(v245, v248);
										(v105, v106, v107) = (v342, v341, v246);
										break 'b10;
									} else {
										(v105, v106, v107) = (v245, v247, v246);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v344 = lda_u64(v43, v108);
						v345 = add64(a0, splat64(208u64 as u64));
						v346 = i5c1d47763806c5bd(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v108, v344, v345, v51);
						v348 = cne_r(v346, splat(4294967295u32 as u32));
						v349 = and_r(v108, v348);
						v350 = any(&v349);
						if v350 {
							v353 = fla((cx.fp as u64).wrapping_add(37376), 56);
							cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v345), &v349, 56);
							v355 = fla((cx.fp as u64).wrapping_add(37384), 56);
							v356 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
							v361 = lda_u32(add64(v356, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v346)), R([vdupq_n_u32(0); 1]))), v349);
							v362 = i9c72a284999934f5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v349, v345, v346);
							v364 = cge_r(v361, v362);
							v365 = and_r(v349, v364);
							v366 = bsl_r(v365, splat(0u32 as u32), v106);
							v367 = orr_r(v105, v365);
							v368 = bic_r(v349, v367);
							v369 = any(&v368);
							if v369 {
								v378 = fla((cx.fp as u64).wrapping_add(43008), 56);
								cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), l64(v345), &v368, 56);
								v380 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
								v381 = fla((cx.fp as u64).wrapping_add(43040), 56);
								v382 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
								v387 = lda_u32(add64(v380, mul64(cat_w(add_r(v382, v346), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v368);
								v388 = i38b8ab5bd56eb9ae(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v368, a0, v387);
								(v391, v392, v393, v394, v395) = (v368, v361, v367, v107, v366);
								'l28: loop {
									'b44: {
										v396 = any(&v391);
										if v396 {
											v406 = clt_r(v392, v362);
											v407 = and_r(v391, v406);
											v408 = any(&v407);
											if v408 {
												'b56: {
													v411 = i0781acebae9071d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v407, a0);
													v413 = ne64(v411, splat64(0u64 as u64));
													v414 = and_r(v407, v413);
													v415 = any(&v414);
													if v415 {
														{ let a = l64(add64(v411, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v414); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v422 = i4b71a452116168eb(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v407, a0, a1, v388, v392);
													v424 = ceq_r(v422, R([vdupq_n_u32(0); 1]));
													v425 = and_r(v407, v424);
													v426 = bic_r(v407, v425);
													v427 = bic_r(v426, v393);
													v428 = any(&v427);
													if v428 {
														v431 = lda_u64(add64(v388, splat64(600u64 as u64)), v427);
														v437 = lda_u32(add64(v388, add64(v431, cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 1])))), v427);
														v438 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v427, a0, a1, v392, v437, a3, a4, v394);
														v439 = bsl_r(v427, v438, v394);
														if a2 {
															v448 = bsl_r(v427, v438, v395);
															v449 = orr_r(v393, v427);
															(v442, v443, v444) = (v449, v439, v448);
															break 'b69;
														} else {
															(v442, v443, v444) = (v393, v439, v395);
															break 'b69;
														}
													} else {
														(v442, v443, v444) = (v393, v394, v395);
														break 'b69;
													}
												}
												v445 = bic_r(v407, v442);
												v446 = any(&v445);
												if v446 {
													v452 = add_r(v392, splat(1u32 as u32));
													(v391, v392, v393, v394, v395) = (v445, v452, v442, v443, v444);
													continue 'l28;
												} else {
													(v398, v399, v400) = (v442, v443, v444);
													break 'b44;
												}
											} else {
												(v398, v399, v400) = (v393, v394, v395);
												break 'b44;
											}
										} else {
											(v398, v399, v400) = (v393, v394, v395);
											break 'b44;
										}
									}
									v401 = bic_r(v368, v398);
									v402 = bsl_r(v401, v399, v400);
									v403 = orr_r(v398, v401);
									(v372, v373, v374) = (v403, v402, v399);
									break 'b25;
								}
							} else {
								(v372, v373, v374) = (v367, v366, v107);
								break 'b25;
							}
						} else {
							(v372, v373, v374) = (v105, v106, v107);
							break 'b25;
						}
					}
					v375 = bic_r(v108, v372);
					v376 = any(&v375);
					if v376 {
						v455 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), l64(v345), &v375, 56);
						v457 = fla((cx.fp as u64).wrapping_add(37416), 56);
						v458 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
						v459 = cle_r(v458, splat(1u32 as u32));
						v460 = v459;
						v461 = bic_r(v375, v460);
						v462 = fla((cx.fp as u64).wrapping_add(37420), 56);
						v463 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
						v467 = ceq_r(orr_r(v459, ceq_r(v463, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v468 = and_r(v375, v467);
						v469 = bsl_r(v468, splat(0u32 as u32), v373);
						v470 = orr_r(v372, v468);
						v471 = bic_r(v375, v470);
						v472 = any(&v471);
						if v472 {
							'b53: {
								v475 = lda_u64(v43, v471);
								v476 = mul_r(splat(8u32 as u32), v51);
								v482 = lda_u32(add64(v475, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v471);
								v483 = lda_u64(v43, v471);
								v489 = lda_u32(add64(v483, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v471);
								v490 = ceq_r(v482, splat(4294967295u32 as u32));
								v491 = v490;
								v492 = bic_r(v471, v491);
								v493 = any(&v492);
								if v493 {
									'b57: {
										v496 = fla((cx.fp as u64).wrapping_add(43264), 80);
										v497 = (l64(a0)[first(&v492) & 7] as u64);
										v499 = eq64(a0, splat64(v497 as u64));
										v500 = bic_r(v492, v499);
										v501 = any(&v500);
										if v501 {
											i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, a0, v482);
											v526 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v492, 80);
											break 'b57;
										} else {
											i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v492, v497, v482);
											v530 = fla((cx.fp as u64).wrapping_add(55296), 80);
											cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v492, 80);
											break 'b57;
										}
									}
									v534 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v535 = bsl_r(v492, v534, splat(0u32 as u32));
									v504 = v535;
									break 'b53;
								} else {
									v504 = splat(0u32 as u32);
									break 'b53;
								}
							}
							'b65: {
								v505 = lda_u64(v45, v471);
								v507 = lda_u32(add64(v505, v64), v471);
								v511 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v507.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v512 = bic_r(v471, v511);
								v514 = bsl_r(v512, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v515 = i83d7d5478da2e1ee(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, a0);
								v516 = v514;
								v517 = i18c445348f5aa66a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, v345, v516, v515);
								v518 = sub_r(R([vdupq_n_u32(0); 1]), v516);
								v519 = i18c445348f5aa66a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v471, v345, v518, v515);
								v521 = ceq_r(v489, splat(4294967295u32 as u32));
								v522 = and_r(v471, v521);
								v523 = any(&v522);
								if v523 {
									v539 = orr_r(v490, ceq_r(v519, R([vdupq_n_u32(0); 1])));
									v540 = and_r(v522, v539);
									v541 = bsl_r(v540, splat(0u32 as u32), v469);
									v542 = orr_r(v470, v540);
									v543 = bic_r(v522, v542);
									v544 = any(&v543);
									if v544 {
										'b78: {
											v553 = fla((cx.fp as u64).wrapping_add(12800), 368);
											v554 = fla((cx.fp as u64).wrapping_add(24576), 368);
											v555 = (l64(a0)[first(&v543) & 7] as u64);
											v557 = eq64(a0, splat64(v555 as u64));
											v558 = bic_r(v543, v557);
											v559 = any(&v558);
											if v559 {
												i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, a0, v482);
												v563 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v543, 368);
												break 'b78;
											} else {
												i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, v555, v482);
												v567 = fla((cx.fp as u64).wrapping_add(55296), 368);
												cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v543, 368);
												break 'b78;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v543, 368);
										v571 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v543, v553);
										(v573, v574, v575, v576, v577) = (v543, v571, v542, v374, v541);
										'l84: loop {
											'b104: {
												v578 = any(&v573);
												if v578 {
													v588 = cne_r(v574, splat(4294967295u32 as u32));
													v589 = and_r(v573, v588);
													v590 = any(&v589);
													if v590 {
														'b120: {
															v593 = i879a217c141b2198(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v589, a0, a1, v51, v482, v574);
															v594 = ceq_r(v593, R([vdupq_n_u32(0); 1]));
															v595 = v594;
															v596 = bic_r(v589, v595);
															v597 = any(&v596);
															if v597 {
																v600 = i481dfe538e462bad(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v596, a0, a1, v51, v574, (-1i64 as i32));
																v602 = bsl_r(v596, ceq_r(v600, R([vdupq_n_u32(0); 1])), v594);
																v605 = v602;
																break 'b120;
															} else {
																v605 = v594;
																break 'b120;
															}
														}
														'b137: {
															v606 = v605;
															v607 = and_r(v589, v606);
															v608 = bic_r(v589, v607);
															v609 = bic_r(v608, v575);
															v610 = any(&v609);
															if v610 {
																v612 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v609, a0, a1, v574, v518, a3, a4, v576);
																v613 = bsl_r(v609, v612, v576);
																if a2 {
																	v622 = bsl_r(v609, v612, v577);
																	v623 = orr_r(v575, v609);
																	(v616, v617, v618) = (v623, v613, v622);
																	break 'b137;
																} else {
																	(v616, v617, v618) = (v575, v613, v577);
																	break 'b137;
																}
															} else {
																(v616, v617, v618) = (v575, v576, v577);
																break 'b137;
															}
														}
														v619 = bic_r(v589, v616);
														v620 = any(&v619);
														if v620 {
															v626 = ie5dab30597087f05(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v619, v553);
															(v573, v574, v575, v576, v577) = (v619, v626, v616, v617, v618);
															continue 'l84;
														} else {
															(v580, v581, v582) = (v616, v617, v618);
															break 'b104;
														}
													} else {
														(v580, v581, v582) = (v575, v576, v577);
														break 'b104;
													}
												} else {
													(v580, v581, v582) = (v575, v576, v577);
													break 'b104;
												}
											}
											v583 = bic_r(v543, v580);
											v584 = bsl_r(v583, v581, v582);
											v585 = orr_r(v580, v583);
											(v547, v548, v549) = (v585, v581, v584);
											break 'b65;
										}
									} else {
										(v547, v548, v549) = (v542, v374, v541);
										break 'b65;
									}
								} else {
									(v547, v548, v549) = (v470, v374, v469);
									break 'b65;
								}
							}
							v550 = bic_r(v471, v547);
							v551 = any(&v550);
							if v551 {
								'b87: {
									v629 = i0781acebae9071d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v550, a0);
									v630 = v517;
									v631 = and_r(v550, v630);
									v632 = bic_r(v550, v630);
									v633 = any(&v631);
									if v633 {
										v636 = bic_r(v631, v521);
										v637 = any(&v636);
										if v637 {
											'b105: {
												v643 = fla((cx.fp as u64).wrapping_add(43264), 80);
												v644 = (l64(a0)[first(&v636) & 7] as u64);
												v646 = eq64(a0, splat64(v644 as u64));
												v647 = bic_r(v636, v646);
												v648 = any(&v647);
												if v648 {
													i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v636, a0, v489);
													v652 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v636, 80);
													break 'b105;
												} else {
													i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v636, v644, v489);
													v656 = fla((cx.fp as u64).wrapping_add(55296), 80);
													cpyb((cx.fp as u64).wrapping_add(43264), (cx.fp as u64).wrapping_add(55296), &v636, 80);
													break 'b105;
												}
											}
											v660 = ld_u32(((cx.fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v661 = bsl_r(v636, v660, splat(0u32 as u32));
											v640 = v661;
											break 'b87;
										} else {
											v640 = splat(0u32 as u32);
											break 'b87;
										}
									} else {
										v640 = splat(v14 as u32);
										break 'b87;
									}
								}
								v641 = bsl_r(v632, v504, v640);
								(v663, v664, v665, v666, v667) = (v550, v504, v547, v548, v549);
								'l96: loop {
									'b116: {
										v668 = any(&v663);
										if v668 {
											v677 = clt_r(v664, v641);
											v678 = and_r(v663, v677);
											v679 = any(&v678);
											if v679 {
												'b131: {
													v683 = ne64(v629, splat64(0u64 as u64));
													v684 = and_r(v678, v683);
													v685 = any(&v684);
													if v685 {
														{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v684); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b131;
													} else {
														break 'b131;
													}
												}
												'b145: {
													v692 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v678, a0, v489, v664);
													v693 = ceq_r(v692, R([vdupq_n_u32(0); 1]));
													v694 = v693;
													v695 = bic_r(v678, v694);
													v696 = any(&v695);
													if v696 {
														v698 = i879a217c141b2198(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v695, a0, a1, v51, v489, v664);
														v700 = bsl_r(v695, ceq_r(v698, R([vdupq_n_u32(0); 1])), v693);
														v703 = v700;
														break 'b145;
													} else {
														v703 = v693;
														break 'b145;
													}
												}
												'b155: {
													v704 = v703;
													v705 = bic_r(v678, v704);
													v706 = any(&v705);
													if v706 {
														v708 = i481dfe538e462bad(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v705, a0, a1, v51, v664, (1i64 as i32));
														v710 = bsl_r(v705, ceq_r(v708, R([vdupq_n_u32(0); 1])), v703);
														v713 = v710;
														break 'b155;
													} else {
														v713 = v703;
														break 'b155;
													}
												}
												'b167: {
													v714 = v713;
													v715 = and_r(v678, v714);
													v716 = bic_r(v678, v715);
													v717 = bic_r(v716, v665);
													v718 = any(&v717);
													if v718 {
														v720 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v717, a0, a1, v664, v516, a3, a4, v666);
														v721 = bsl_r(v717, v720, v666);
														if a2 {
															v730 = bsl_r(v717, v720, v667);
															v731 = orr_r(v665, v717);
															(v724, v725, v726) = (v731, v721, v730);
															break 'b167;
														} else {
															(v724, v725, v726) = (v665, v721, v667);
															break 'b167;
														}
													} else {
														(v724, v725, v726) = (v665, v666, v667);
														break 'b167;
													}
												}
												v727 = bic_r(v678, v724);
												v728 = any(&v727);
												if v728 {
													v734 = add_r(v664, splat(1u32 as u32));
													(v663, v664, v665, v666, v667) = (v727, v734, v724, v725, v726);
													continue 'l96;
												} else {
													(v670, v671, v672) = (v724, v725, v726);
													break 'b116;
												}
											} else {
												(v670, v671, v672) = (v665, v666, v667);
												break 'b116;
											}
										} else {
											(v670, v671, v672) = (v665, v666, v667);
											break 'b116;
										}
									}
									v673 = bic_r(v550, v670);
									v674 = any(&v673);
									if v674 {
										v739 = orr_r(v490, ceq_r(v519, R([vdupq_n_u32(0); 1])));
										v740 = and_r(v673, v739);
										v741 = bsl_r(v740, v671, v672);
										v742 = orr_r(v670, v740);
										v743 = bic_r(v673, v742);
										v744 = any(&v743);
										if v744 {
											(v749, v750) = (v743, v489);
											'l140: loop {
												'b154: {
													v751 = any(&v749);
													if v751 {
														v758 = cne_r(v750, splat(4294967295u32 as u32));
														v761 = and_r(v758, cne_r(v750, v482));
														v762 = and_r(v749, v761);
														v763 = any(&v762);
														if v763 {
															'b162: {
																v766 = fla((cx.fp as u64).wrapping_add(13312), 80);
																v767 = (l64(a0)[first(&v762) & 7] as u64);
																v769 = eq64(a0, splat64(v767 as u64));
																v770 = bic_r(v762, v769);
																v771 = any(&v770);
																if v771 {
																	i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v762, a0, v750);
																	v775 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v762, 80);
																	break 'b162;
																} else {
																	i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v762, v767, v750);
																	v779 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v762, 80);
																	break 'b162;
																}
															}
															v783 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v784 = bsl_r(v762, v783, v750);
															v785 = bic_r(v762, v742);
															(v749, v750) = (v785, v784);
															continue 'l140;
														} else {
															break 'b154;
														}
													} else {
														break 'b154;
													}
												}
												'b164: {
													v754 = ceq_r(v750, v482);
													v755 = and_r(v743, v754);
													v756 = any(&v755);
													if v756 {
														v787 = bsl_r(v755, v489, v750);
														(v796, v797, v798, v799, v800, v801) = (v755, v787, splat(v14 as u32), v742, v671, v741);
														'l163: loop {
															'b176: {
																v802 = any(&v796);
																if v802 {
																	v809 = cne_r(v797, v482);
																	v810 = and_r(v796, v809);
																	v811 = any(&v810);
																	if v811 {
																		'b182: {
																			v814 = fla((cx.fp as u64).wrapping_add(13312), 80);
																			v815 = fla((cx.fp as u64).wrapping_add(15872), 80);
																			v816 = (l64(a0)[first(&v810) & 7] as u64);
																			v818 = eq64(a0, splat64(v816 as u64));
																			v819 = bic_r(v810, v818);
																			v820 = any(&v819);
																			if v820 {
																				i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, a0, v797);
																				v824 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v810, 80);
																				break 'b182;
																			} else {
																				i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, v816, v797);
																				v828 = fla((cx.fp as u64).wrapping_add(46080), 80);
																				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v810, 80);
																				break 'b182;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v810, 80);
																		v833 = ld_u32(((cx.fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v834 = bsl_r(v810, v833, v798);
																		v835 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v810, v814);
																		(v837, v838, v839, v840, v841) = (v810, 0u32, v799, v800, v801);
																		'l186: loop {
																			'b194: {
																				v842 = any(&v837);
																				if v842 {
																					v851 = clt_r(splat(v838 as u32), v835);
																					v852 = and_r(v837, v851);
																					v853 = any(&v852);
																					if v853 {
																						'b200: {
																							v857 = ne64(v629, splat64(0u64 as u64));
																							v858 = and_r(v852, v857);
																							v859 = any(&v858);
																							if v859 {
																								{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v858); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																								break 'b200;
																							} else {
																								break 'b200;
																							}
																						}
																						'b206: {
																							v866 = i34b8ecb3e1c06378(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v852, a0, v814, splat(v838 as u32));
																							v867 = ceq_r(v866, splat(4294967295u32 as u32));
																							v869 = orr_r(v867, cge_r(v866, v504));
																							v870 = v869;
																							v871 = bic_r(v852, v870);
																							v872 = any(&v871);
																							if v872 {
																								v874 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v871, a0, v834, v866);
																								v876 = bsl_r(v871, ceq_r(v874, R([vdupq_n_u32(0); 1])), v869);
																								v879 = v876;
																								break 'b206;
																							} else {
																								v879 = v869;
																								break 'b206;
																							}
																						}
																						'b212: {
																							v880 = v879;
																							v881 = bic_r(v852, v880);
																							v882 = any(&v881);
																							if v882 {
																								v884 = i879a217c141b2198(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v881, a0, a1, v51, v482, v866);
																								v886 = bsl_r(v881, ceq_r(v884, R([vdupq_n_u32(0); 1])), v879);
																								v889 = v886;
																								break 'b212;
																							} else {
																								v889 = v879;
																								break 'b212;
																							}
																						}
																						'b220: {
																							v890 = v889;
																							v891 = bic_r(v852, v890);
																							v892 = any(&v891);
																							if v892 {
																								v894 = i481dfe538e462bad(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v891, a0, a1, v51, v866, (-1i64 as i32));
																								v896 = bsl_r(v891, ceq_r(v894, R([vdupq_n_u32(0); 1])), v889);
																								v899 = v896;
																								break 'b220;
																							} else {
																								v899 = v889;
																								break 'b220;
																							}
																						}
																						'b227: {
																							v900 = v899;
																							v901 = and_r(v852, v900);
																							v902 = bic_r(v852, v901);
																							v903 = bic_r(v902, v839);
																							v904 = any(&v903);
																							if v904 {
																								v906 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v903, a0, a1, v866, v518, a3, a4, v840);
																								v907 = bsl_r(v903, v906, v840);
																								if a2 {
																									v916 = bsl_r(v903, v906, v841);
																									v917 = orr_r(v839, v903);
																									(v910, v911, v912) = (v917, v907, v916);
																									break 'b227;
																								} else {
																									(v910, v911, v912) = (v839, v907, v841);
																									break 'b227;
																								}
																							} else {
																								(v910, v911, v912) = (v839, v840, v841);
																								break 'b227;
																							}
																						}
																						v913 = bic_r(v852, v910);
																						v914 = any(&v913);
																						if v914 {
																							v920 = v838.wrapping_add(1u32);
																							(v837, v838, v839, v840, v841) = (v913, v920, v910, v911, v912);
																							continue 'l186;
																						} else {
																							(v844, v845, v846) = (v910, v911, v912);
																							break 'b194;
																						}
																					} else {
																						(v844, v845, v846) = (v839, v840, v841);
																						break 'b194;
																					}
																				} else {
																					(v844, v845, v846) = (v839, v840, v841);
																					break 'b194;
																				}
																			}
																			v847 = bic_r(v810, v844);
																			v848 = bsl_r(v847, v834, v797);
																			(v796, v797, v798, v799, v800, v801) = (v847, v848, v834, v844, v845, v846);
																			continue 'l163;
																		}
																	} else {
																		break 'b176;
																	}
																} else {
																	break 'b176;
																}
															}
															v804 = bic_r(v755, v799);
															v805 = bsl_r(v804, v800, v801);
															v806 = orr_r(v799, v804);
															(v790, v791, v792) = (v806, v800, v805);
															break 'b164;
														}
													} else {
														(v790, v791, v792) = (v742, v671, v741);
														break 'b164;
													}
												}
												v793 = bic_r(v743, v790);
												v794 = any(&v793);
												if v794 {
													(v925, v926, v927, v928, v929) = (v793, 0u32, v790, v791, v792);
													'l177: loop {
														'b185: {
															v930 = any(&v925);
															if v930 {
																v939 = clt_r(splat(v926 as u32), v504);
																v940 = and_r(v925, v939);
																v941 = any(&v940);
																if v941 {
																	'b191: {
																		v945 = ne64(v629, splat64(0u64 as u64));
																		v946 = and_r(v940, v945);
																		v947 = any(&v946);
																		if v947 {
																			{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v946); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b191;
																		} else {
																			break 'b191;
																		}
																	}
																	'b199: {
																		v954 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v940, a0, v482, splat(v926 as u32));
																		v955 = ceq_r(v954, R([vdupq_n_u32(0); 1]));
																		v956 = v955;
																		v957 = bic_r(v940, v956);
																		v958 = any(&v957);
																		if v958 {
																			v960 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v957, a0, v489, splat(v926 as u32));
																			v961 = bsl_r(v957, v960, v955);
																			v964 = v961;
																			break 'b199;
																		} else {
																			v964 = v955;
																			break 'b199;
																		}
																	}
																	'b205: {
																		v965 = v964;
																		v966 = bic_r(v940, v965);
																		v967 = any(&v966);
																		if v967 {
																			v969 = i879a217c141b2198(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v966, a0, a1, v51, v482, splat(v926 as u32));
																			v971 = bsl_r(v966, ceq_r(v969, R([vdupq_n_u32(0); 1])), v964);
																			v974 = v971;
																			break 'b205;
																		} else {
																			v974 = v964;
																			break 'b205;
																		}
																	}
																	'b211: {
																		v975 = v974;
																		v976 = bic_r(v940, v975);
																		v977 = any(&v976);
																		if v977 {
																			v979 = i481dfe538e462bad(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v976, a0, a1, v51, splat(v926 as u32), (-1i64 as i32));
																			v981 = bsl_r(v976, ceq_r(v979, R([vdupq_n_u32(0); 1])), v974);
																			v984 = v981;
																			break 'b211;
																		} else {
																			v984 = v974;
																			break 'b211;
																		}
																	}
																	'b219: {
																		v985 = v984;
																		v986 = and_r(v940, v985);
																		v987 = bic_r(v940, v986);
																		v988 = bic_r(v987, v927);
																		v989 = any(&v988);
																		if v989 {
																			v991 = i381ba790f865fef8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v988, a0, a1, splat(v926 as u32), v518, a3, a4, v928);
																			v992 = bsl_r(v988, v991, v928);
																			if a2 {
																				v1001 = bsl_r(v988, v991, v929);
																				v1002 = orr_r(v927, v988);
																				(v995, v996, v997) = (v1002, v992, v1001);
																				break 'b219;
																			} else {
																				(v995, v996, v997) = (v927, v992, v929);
																				break 'b219;
																			}
																		} else {
																			(v995, v996, v997) = (v927, v928, v929);
																			break 'b219;
																		}
																	}
																	v998 = bic_r(v940, v995);
																	v999 = any(&v998);
																	if v999 {
																		v1005 = v926.wrapping_add(1u32);
																		(v925, v926, v927, v928, v929) = (v998, v1005, v995, v996, v997);
																		continue 'l177;
																	} else {
																		(v932, v933, v934) = (v995, v996, v997);
																		break 'b185;
																	}
																} else {
																	(v932, v933, v934) = (v927, v928, v929);
																	break 'b185;
																}
															} else {
																(v932, v933, v934) = (v927, v928, v929);
																break 'b185;
															}
														}
														v935 = bic_r(v793, v932);
														v936 = bsl_r(v935, v933, v934);
														v60 = v936;
														break 'b5;
													}
												} else {
													v60 = v792;
													break 'b5;
												}
											}
										} else {
											v60 = v741;
											break 'b5;
										}
									} else {
										v60 = v672;
										break 'b5;
									}
								}
							} else {
								v60 = v549;
								break 'b5;
							}
						} else {
							v60 = v469;
							break 'b5;
						}
					} else {
						v60 = v373;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = i13f4c3737acea2fc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `scan_gather`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice27ae3c433f6839(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ia48a00b1911eeab3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((cx.fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((cx.fp as u64).wrapping_add(3840), 8);
					icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v69, a6, a7, a8);
					v72 = fla((cx.fp as u64).wrapping_add(8192), 8);
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(8192), &v2, 8);
					cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(3840), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let i = words1(v85); stj_u32(v81, v40, |j| ((0u64.wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = iea0e521bc70ab09d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, bsl_r(v97, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((cx.fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((cx.fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice36070e46d4945c(cx: Cx) {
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
	i2dc15dbcce81513a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

