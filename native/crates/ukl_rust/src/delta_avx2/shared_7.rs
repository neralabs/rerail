//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a01cd50326deca4(cx: Cx) {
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
	ib8ba67cce89dcf60(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a0a0d277da17bd8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `enc_join`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a2442b01741f750(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v4: R<1>;
	let mut v10: i64;
	let mut v17: u32;
	let mut v37: R<2>;
	let mut v38: i64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: R<2>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v199: R<2>;
	let mut v203: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v206: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	v4 = k;
	v10 = 0i64;
	v17 = 0u32;
	v37 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
	v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	v39 = fla((cx.fp as u64).wrapping_add(12800), 88);
	v40 = add64(v39, splat64(40u64 as u64));
	v41 = (!0u64);
	v42 = (cx.fp as u64).wrapping_add(21504);
	v43 = v42.wrapping_add(0u64);
	(((v43 as u64)) as *mut u64).write_unaligned(v41);
	v45 = v42.wrapping_add(8u64);
	(((v45 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v47 = (cx.fp as u64).wrapping_add(15616);
	core::ptr::copy((v42 as u64) as *const u8, (v47 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), [(v47 as u64); 8], &v4, 16);
	v50 = add64(v39, splat64(56u64 as u64));
	(((v43 as u64)) as *mut u64).write_unaligned(0u64);
	(((v45 as u64)) as *mut i64).write_unaligned(v38);
	v53 = (cx.fp as u64).wrapping_add(16128);
	core::ptr::copy((v42 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), [(v53 as u64); 8], &v4, 16);
	v56 = add64(a1, splat64(20u64 as u64));
	v57 = lda_u32(v56, v4);
	(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73) = (v4, 0u32, splat(v17 as u32), splat(v17 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v10 as u64), splat64(v38 as u64), splat64(v10 as u64), splat64(v38 as u64), splat64(v10 as u64), splat(v17 as u32), splat(v17 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v74 = any(&v59);
			if v74 {
				v88 = v60.wrapping_mul(128u32);
				v89 = lda_u32(v56, v59);
				v91 = clt_r(splat(v88 as u32), v89);
				v92 = and_r(v59, v91);
				v93 = any(&v92);
				if v93 {
					v97 = lda_u32(add64(a1, splat64(24u64 as u64)), v92);
					v99 = lda_u32(add64(a1, splat64(28u64 as u64)), v92);
					v101 = add_r(v97, mul_r(splat(v60 as u32), v99));
					v102 = lda_u32(v56, v92);
					v103 = sub_r(v102, splat(v88 as u32));
					v105 = clt_r(splat(128u32 as u32), v103);
					v106 = and_r(v92, v105);
					v107 = bic_r(v92, v105);
					v109 = bsl_r(v107, v103, bsl_r(v106, splat(128u32 as u32), v61));
					v110 = bsl_r(v92, v109, v62);
					v113 = lda_u64(add64(v37, cat_w(v101, R([vdupq_n_u32(0); 1]))), v92);
					v117 = lda_u64(add64(v37, cat_w(add_r(v101, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					v118 = fla((cx.fp as u64).wrapping_add(18176), 16);
					v122 = lda_u64(add64(v37, cat_w(add_r(v101, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					{ let i = words1(iota(0)); stj_u64(v92, v122, |j| (((cx.fp as u64).wrapping_add(18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v124 = fla((cx.fp as u64).wrapping_add(18184), 16);
					v128 = lda_u64(add64(v37, cat_w(add_r(v101, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					{ let i = words1(iota(0)); stj_u64(v92, v128, |j| (((cx.fp as u64).wrapping_add(18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v130 = fla((cx.fp as u64).wrapping_add(18688), 16);
					v134 = lda_u64(add64(v37, cat_w(add_r(v101, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					{ let i = words1(iota(0)); stj_u64(v92, v134, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v136 = fla((cx.fp as u64).wrapping_add(18696), 16);
					v140 = lda_u64(add64(v37, cat_w(add_r(v101, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					{ let i = words1(iota(0)); stj_u64(v92, v140, |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v145 = lda_u32(add64(v37, cat_w(add_r(v101, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					sta_u64(add64(v37, cat_w(add_r(v101, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v92, v63);
					sta_u32(add64(v37, cat_w(add_r(v101, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v92, v64);
					v155 = lt64s(v113, v65);
					v156 = and_r(v92, v155);
					v157 = bic_r(v92, v155);
					v159 = bsl_w(v157, v65, bsl_w(v156, v113, v66));
					v160 = bsl_w(v92, v159, v65);
					v162 = lt64s(v67, v117);
					v163 = and_r(v92, v162);
					v164 = bic_r(v92, v162);
					v166 = bsl_w(v164, v67, bsl_w(v163, v117, v68));
					v167 = bsl_w(v92, v166, v67);
					v169 = lt64s(v69, v113);
					v170 = and_r(v92, v169);
					v171 = bic_r(v92, v169);
					v173 = bsl_w(v171, v69, bsl_w(v170, v113, v70));
					v174 = bsl_w(v92, v173, v69);
					v175 = fla((cx.fp as u64).wrapping_add(19456), 16);
					iba3d60b0924ffdbe(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v92, v40, v118);
					v177 = fla((cx.fp as u64).wrapping_add(22528), 16);
					cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(22528), &v92, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19456), iota(0), 16), &v92, 16);
					v180 = fla((cx.fp as u64).wrapping_add(19968), 16);
					i667ee7253273075a(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v92, v50, v130);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(22528), &v92, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19968), iota(0), 16), &v92, 16);
					v186 = bsl_r(v92, add_r(v64, and_r(v145, splat(65535u32 as u32))), v64);
					v187 = cat_w(v110, R([vdupq_n_u32(0); 1]));
					v188 = v117;
					v190 = sub64(v188, v113);
					v191 = { let w0 = l64(v190); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v193 = bsl_r(v92, (lo::<1, 2>(v191)), v71);
					v195 = bsl_r(v92, sub_r(splat(64u32 as u32), v193), v72);
					v199 = bsl_w(v92, add64(v63, mul64(v187, cat_w(v195, R([vdupq_n_u32(0); 1])))), v63);
					v203 = bsl_r(v92, orr_r(v73, cne_r(R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v73);
					if v93 {
						v206 = v60.wrapping_add(1u32);
						(v59, v60, v61, v62, v63, v64, v65, v66, v67, v68, v69, v70, v71, v72, v73) = (v92, v206, v109, v110, v199, v186, v160, v159, v167, v166, v174, v173, v193, v195, v203);
						continue 'l1;
					} else {
						(v76, v77, v78, v79, v80, v81) = (v160, v167, v199, v186, v174, v203);
						break 'b6;
					}
				} else {
					(v76, v77, v78, v79, v80, v81) = (v65, v67, v63, v64, v69, v73);
					break 'b6;
				}
			} else {
				(v76, v77, v78, v79, v80, v81) = (v65, v67, v63, v64, v69, v73);
				break 'b6;
			}
		}
		'b11: {
			v82 = lda_u32(v56, v4);
			v84 = ceq_r(v82, splat(0u32 as u32));
			v85 = bic_r(v4, v84);
			v86 = any(&v85);
			if v86 {
				v209 = i7efa98237ca75d6e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v85, a0, a1, 0u32);
				v210 = bsl_w(v85, v209, splat64((0i64 as i64) as u64));
				v213 = v210;
				break 'b11;
			} else {
				v213 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			v214 = lda_u32(v56, v4);
			v216 = ceq_r(v214, splat(0u32 as u32));
			v217 = bic_r(v4, v216);
			v218 = any(&v217);
			if v218 {
				v220 = lda_u32(v56, v217);
				v222 = i55a7fe8bce3ecc0d(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v217, a0, a1, sub_r(v220, splat(1u32 as u32)));
				v223 = lda_u32(v56, v217);
				v224 = i6571349c27848500(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v217, v213, v222, v223);
				v225 = bsl_w(v217, v224, splat64((0i64 as i64) as u64));
				v228 = v225;
				break 'b14;
			} else {
				v228 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64(add64(v37, cat_w(a2, R([vdupq_n_u32(0); 1]))), v4, v76);
		sta_u64(add64(v37, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v77);
		v238 = add64(v37, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
		v239 = fla((cx.fp as u64).wrapping_add(12840), 88);
		v240 = ld_u64(((cx.fp as u64).wrapping_add(12840)) as *const u8, iota(0), 88);
		sta_u64(v238, v4, v240);
		v244 = add64(v37, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
		v245 = fla((cx.fp as u64).wrapping_add(12848), 88);
		v246 = ld_u64(((cx.fp as u64).wrapping_add(12848)) as *const u8, iota(0), 88);
		sta_u64(v244, v4, v246);
		v250 = add64(v37, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
		v251 = fla((cx.fp as u64).wrapping_add(12856), 88);
		v252 = ld_u64(((cx.fp as u64).wrapping_add(12856)) as *const u8, iota(0), 88);
		sta_u64(v250, v4, v252);
		v256 = add64(v37, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
		v257 = fla((cx.fp as u64).wrapping_add(12864), 88);
		v258 = ld_u64(((cx.fp as u64).wrapping_add(12864)) as *const u8, iota(0), 88);
		sta_u64(v256, v4, v258);
		sta_u64(add64(v37, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v78);
		sta_u32(add64(v37, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v79);
		sta_u32(add64(v37, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v57);
		sta_u64(add64(v37, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v80);
		sta_u64(add64(v37, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v213);
		sta_u64(add64(v37, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 1]))), v4, v228);
		v286 = add64(v37, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 1])));
		v287 = v81;
		v288 = bic_r(v4, v287);
		sta_u32(v286, v4, bsl_r(v288, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a3cf10ccffc715a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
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
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v145: u32;
	let mut v128: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v151: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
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
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				v109 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v109.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v115 = v70.wrapping_add(8u64);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v54, v119);
						v122 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v125 = v120.wrapping_add(((((v122 as u32)) as u64)));
						if v106 {
							v145 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v145)) {
								v128 = 0u32;
								'l17: loop {
									v131 = (344u32.wrapping_add(4u32.wrapping_mul(v128)) as u64);
									v132 = v117.wrapping_add(v131);
									v134 = (((v125.wrapping_add(v131) as u64)) as *const u32).read_unaligned();
									(((v132 as u64)) as *mut u32).write_unaligned(v134);
									if v106 {
										v151 = v128.wrapping_add(1u32);
										if v106 {
											if ((v151 < v145)) {
												v128 = v151;
												continue 'l17;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v137 = (((v115 as u64)) as *const u32).read_unaligned();
					v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i916a1457ac6fd511(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v105, v138, v142);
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

/// `wv_px_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a524cb08654e7ad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v16: bool;
	let mut v19: u32;
	let mut v20: bool;
	let mut v21: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: bool;
	let mut v44: R<1>;
	let mut v60: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v49: u32;
	let mut v50: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v52: u32;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v98: u32;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u32;
	let mut v81: bool;
	let mut v84: bool;
	let mut v87: bool;
	let mut v93: bool;
	let mut v91: bool;
	let mut v94: bool;
	'b4: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		if ((0u32 <= a3)) {
			(v19, v20, v21) = (0u32, v16, v12);
			'l3: loop {
				'b9: {
					v23 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
					v28 = (((a0.wrapping_add(((v23.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
					v30 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v35 = (((a0.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v28)) as u64))) as u64)) as *const u32).read_unaligned();
					v39 = (((a0.wrapping_add(((v35.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v40 = (1u32 < v39);
					if v40 {
						v60 = (v19 < a3);
						if v60 {
							v63 = v60;
							break 'b9;
						} else {
							v66 = (1u32 < a4);
							v63 = v66;
							break 'b9;
						}
					} else {
						v63 = v40;
						break 'b9;
					}
				}
				'b13: {
					if v63 {
						(v49, v50, v51) = (1u32, v20, v21);
						'l12: loop {
							'b18: {
								v52 = i6be7be692617f40e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1, a2, v19, v49);
								if ((v52 == a5)) {
									v70 = orr_r(v51, v4);
									(v73, v74) = (v70, false);
									break 'b18;
								} else {
									(v73, v74) = (v51, v50);
									break 'b18;
								}
							}
							v75 = bic_r(v4, v73);
							v76 = any(&v75);
							if v76 {
								v78 = v49.wrapping_add(1u32);
								if v76 {
									'b31: {
										v81 = (v78 < v39);
										if v81 {
											'b32: {
												v84 = (v19 < a3);
												if v84 {
													v93 = v84;
													break 'b32;
												} else {
													v91 = if any(&v75) { ((v78 < a4)) } else { v84 };
													v93 = v91;
													break 'b32;
												}
											}
											v94 = if any(&v75) { v93 } else { v81 };
											v87 = v94;
											break 'b31;
										} else {
											v87 = v81;
											break 'b31;
										}
									}
									if v87 {
										(v49, v50, v51) = (v78, v74, v73);
										continue 'l12;
									} else {
										(v55, v56) = (v73, v74);
										break 'b13;
									}
								} else {
									(v55, v56) = (v73, v74);
									break 'b13;
								}
							} else {
								(v55, v56) = (v73, v74);
								break 'b13;
							}
						}
					} else {
						(v55, v56) = (v21, v20);
						break 'b13;
					}
				}
				v57 = bic_r(v4, v55);
				v58 = any(&v57);
				if v58 {
					v98 = v19.wrapping_add(1u32);
					if v58 {
						if ((v98 <= a3)) {
							(v19, v20, v21) = (v98, v56, v55);
							continue 'l3;
						} else {
							(v42, v43) = (v55, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v55, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v55, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v12, v16);
			break 'b4;
		}
	}
	v44 = bic_r(v4, v42);
	return (if any(&v44) { true } else { v43 });
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a726d17f6f2b207(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i90bf819ab7ad78fc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a82c9fa95a80a29(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `merge_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a84812d75e05173(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v102 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v48, v101);
				i973e6dbbfac8d5eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v102, v65.wrapping_add(8u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b2d8b4bb75761ac(cx: Cx) {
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
	ieacd99352239234a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b50ef1ff329defa(cx: Cx) {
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
	iff3e179dff5b2d01(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b65611092d44e67(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v20 = lda_u32(a1, v0);
		v22 = ceq_r(v20, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u32(add64(a1, splat64(16u64 as u64)), v23);
			v28 = add_r(v27, splat(a2 as u32));
			v30 = lda_u32(add64(a1, splat64(4u64 as u64)), v23);
			v31 = i067593c17d0b3f50(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v23, a0, v28, v30);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = lda_u32(a1, v36);
				v41 = ceq_r(v39, splat(1u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(a1, splat64(12u64 as u64));
					v49 = lda_u32(v48, v42);
					v50 = i6106bfb3111b479b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v49, a2);
					v52 = lda_u64(add64(a0, splat64(216u64 as u64)), v42);
					v53 = lda_u32(v48, v42);
					v54 = i3f63bd7795caa5b1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, v52, v53);
					v55 = i067593c17d0b3f50(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v42, a0, v50, v54);
					v56 = bsl_w(v42, v55, v35);
					v57 = orr_r(v34, v42);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v34, v35);
					break 'b9;
				}
			}
			v62 = bic_r(v36, v60);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = lda_u32(a1, v62);
					v67 = ceq_r(v65, splat(2u32 as u32));
					v68 = and_r(v62, v67);
					v69 = any(&v68);
					if v69 {
						v73 = lda_u32(add64(a1, splat64(12u64 as u64)), v68);
						v74 = i6106bfb3111b479b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v68, a0, v73, a2);
						v76 = bsl_w(v68, cat_w(v74, R([vdupq_n_u32(0); 1])), v61);
						v77 = orr_r(v60, v68);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v60, v61);
						break 'b14;
					}
				}
				v82 = bic_r(v62, v80);
				v83 = any(&v82);
				if v83 {
					'b19: {
						v85 = lda_u32(a1, v82);
						v87 = ceq_r(v85, splat(3u32 as u32));
						v88 = and_r(v82, v87);
						v89 = any(&v88);
						if v89 {
							v93 = lda_u64(add64(a0, splat64(240u64 as u64)), v88);
							v95 = lda_u32(add64(a0, splat64(296u64 as u64)), v88);
							v97 = lda_u32(add64(a1, splat64(12u64 as u64)), v88);
							v99 = lda_u32(add64(a0, splat64(304u64 as u64)), v88);
							v106 = lda_u64(add64(v93, cat_w(add_r(v95, mul_r(splat(8u32 as u32), add_r(mul_r(v97, v99), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v88);
							v107 = bsl_w(v88, v106, v81);
							v108 = orr_r(v80, v88);
							(v111, v112) = (v108, v107);
							break 'b19;
						} else {
							(v111, v112) = (v80, v81);
							break 'b19;
						}
					}
					v113 = bic_r(v82, v111);
					v114 = any(&v113);
					if v114 {
						v117 = lda_u64(add64(a0, splat64(240u64 as u64)), v113);
						v119 = lda_u32(add64(a0, splat64(292u64 as u64)), v113);
						v121 = lda_u32(add64(a1, splat64(12u64 as u64)), v113);
						v123 = lda_u32(add64(a0, splat64(304u64 as u64)), v113);
						v131 = lda_u32(add64(v117, cat_w(add_r(v119, mul_r(splat(4u32 as u32), add_r(mul_r(v121, add_r(v123, splat(1u32 as u32))), splat(a2 as u32)))), R([vdupq_n_u32(0); 1]))), v113);
						v133 = bsl_w(v113, cat_w(v131, R([vdupq_n_u32(0); 1])), v112);
						v46 = v133;
						break 'b8;
					} else {
						v46 = v112;
						break 'b8;
					}
				} else {
					v46 = v81;
					break 'b8;
				}
			} else {
				v46 = v61;
				break 'b8;
			}
		} else {
			v46 = v35;
			break 'b8;
		}
	}
	return v46;
}

/// `replace_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b8508a21800a8c9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v38: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v39: bool;
	let mut v45: bool;
	let mut v47: bool;
	let mut v50: bool;
	let mut v52: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v81: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v99: R<1>;
	let mut v102: u64;
	let mut v103: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v122: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v157: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v207: u32;
	'b3: {
		v3 = k;
		v12 = 0u32;
		v19 = (((a1 as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v28 = (v19 as u32);
		v29 = (v21 != 0u32);
		if v29 {
			v38 = 0u32;
			break 'b3;
		} else {
			v33 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v35 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v33 < v35)) {
				v38 = v33;
				break 'b3;
			} else {
				v38 = v35;
				break 'b3;
			}
		}
	}
	'b8: {
		v39 = (v23 != 0u32);
		if v39 {
			v45 = v39;
			break 'b8;
		} else {
			v45 = v29;
			break 'b8;
		}
	}
	'b11: {
		if v45 {
			v47 = (v28 != 4294967295u32);
			v50 = v47;
			break 'b11;
		} else {
			v50 = v45;
			break 'b11;
		}
	}
	'b14: {
		if v50 {
			v52 = id110e1a5906b0abf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, a0, v28);
			v55 = v52;
			break 'b14;
		} else {
			v55 = 0u32;
			break 'b14;
		}
	}
	(v57, v58, v59) = (v3, a4, splat(0u32 as u32));
	'l15: loop {
		'b20: {
			v60 = any(&v57);
			if v60 {
				v63 = clt_r(v58, splat(v55 as u32));
				v64 = and_r(v57, v63);
				v65 = any(&v64);
				if v65 {
					v68 = i178db1997d397855(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, v28, v58, a2, v25, v21, 0u64, splat(0u32 as u32));
					v70 = bsl_r(v64, add_r(v59, v68), v59);
					if v65 {
						v73 = add_r(v58, splat(a5 as u32));
						(v57, v58, v59) = (v64, v73, v70);
						continue 'l15;
					} else {
						(v76, v77, v78) = (v3, a4, v70);
						break 'b20;
					}
				} else {
					(v76, v77, v78) = (v3, a4, v59);
					break 'b20;
				}
			} else {
				(v76, v77, v78) = (v3, a4, v59);
				break 'b20;
			}
		}
		'l20: loop {
			'b27: {
				v79 = any(&v76);
				if v79 {
					v89 = clt_r(v77, splat(v38 as u32));
					v90 = and_r(v76, v89);
					v91 = any(&v90);
					if v91 {
						v94 = icb7ee480c02cec13(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v28, a2, v77, v25, v27, 0u64, splat(0u32 as u32));
						v96 = bsl_r(v90, add_r(v78, v94), v78);
						if v91 {
							v99 = add_r(v77, splat(a5 as u32));
							(v76, v77, v78) = (v90, v99, v96);
							continue 'l20;
						} else {
							v81 = v96;
							break 'b27;
						}
					} else {
						v81 = v78;
						break 'b27;
					}
				} else {
					v81 = v78;
					break 'b27;
				}
			}
			'b32: {
				v82 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v81, a4, a5, a6);
				v84 = ceq_r(a4, splat(0u32 as u32));
				v85 = and_r(v3, v84);
				v86 = any(&v85);
				if v86 {
					v102 = a7.wrapping_add(0u64);
					v103 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v85, a3, v82);
					(((v102 as u64)) as *mut u32).write_unaligned(v103);
					break 'b32;
				} else {
					break 'b32;
				}
			}
			'b36: {
				v109 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v55)) {
					(v112, v113, v114) = (0u32, splat(v12 as u32), splat(0u32 as u32));
					'l35: loop {
						'b41: {
							v115 = add_r(splat(v112 as u32), a4);
							v117 = clt_r(v115, splat(v55 as u32));
							v118 = and_r(v3, v117);
							v119 = bic_r(v3, v117);
							v120 = any(&v118);
							if v120 {
								v127 = ibc88cec00a5fdf2f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v118, a0, v28, v115, a2, v25, v21, 0u64, 0u32);
								v128 = bsl_r(v118, v127, v113);
								v131 = v128;
								break 'b41;
							} else {
								v131 = v113;
								break 'b41;
							}
						}
						'b47: {
							v132 = bsl_r(v119, splat(0u32 as u32), v131);
							v133 = fla((cx.fp as u64).wrapping_add(10496), 8);
							v134 = fla((cx.fp as u64).wrapping_add(10752), 8);
							ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v132, a4, a5, a6);
							v136 = fla((cx.fp as u64).wrapping_add(14848), 8);
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v3, 8);
							v139 = cne_r(v132, splat(0u32 as u32));
							v142 = and_r(v139, splat(if ((v109 != 4294967295u32)) { u32::MAX } else { 0 }));
							v143 = and_r(v3, v142);
							v144 = any(&v143);
							if v144 {
								v146 = add_r(splat(v109 as u32), v114);
								v147 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v149 = i178db1997d397855(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v143, a0, v28, v115, a2, v25, v21, a3, add_r(v146, v147));
								break 'b47;
							} else {
								break 'b47;
							}
						}
						v152 = fla((cx.fp as u64).wrapping_add(10500), 8);
						v153 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v154 = add_r(v114, v153);
						v155 = any(&v3);
						if v155 {
							v157 = v112.wrapping_add(a5);
							if v155 {
								if ((v157 < v55)) {
									(v112, v113, v114) = (v157, v132, v154);
									continue 'l35;
								} else {
									v122 = v154;
									break 'b36;
								}
							} else {
								v122 = v154;
								break 'b36;
							}
						} else {
							v122 = v154;
							break 'b36;
						}
					}
				} else {
					v122 = splat(0u32 as u32);
					break 'b36;
				}
			}
			if ((0u32 < v38)) {
				(v165, v166, v167) = (0u32, splat(v12 as u32), v122);
				'l42: loop {
					'b48: {
						v168 = add_r(splat(v165 as u32), a4);
						v170 = clt_r(v168, splat(v38 as u32));
						v171 = and_r(v3, v170);
						v172 = bic_r(v3, v170);
						v173 = any(&v171);
						if v173 {
							v177 = i005632dc34262cf4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, a0, v28, a2, v168, v25, v27, 0u64, 0u32);
							v178 = bsl_r(v171, v177, v166);
							v181 = v178;
							break 'b48;
						} else {
							v181 = v166;
							break 'b48;
						}
					}
					'b55: {
						v182 = bsl_r(v172, splat(0u32 as u32), v181);
						v183 = fla((cx.fp as u64).wrapping_add(10496), 8);
						v184 = fla((cx.fp as u64).wrapping_add(10752), 8);
						ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v182, a4, a5, a6);
						v186 = fla((cx.fp as u64).wrapping_add(14848), 8);
						cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v3, 8);
						cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v3, 8);
						v189 = cne_r(v182, splat(0u32 as u32));
						v192 = and_r(v189, splat(if ((v109 != 4294967295u32)) { u32::MAX } else { 0 }));
						v193 = and_r(v3, v192);
						v194 = any(&v193);
						if v194 {
							v196 = add_r(splat(v109 as u32), v167);
							v197 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
							v199 = icb7ee480c02cec13(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v193, a0, v28, a2, v168, v25, v27, a3, add_r(v196, v197));
							break 'b55;
						} else {
							break 'b55;
						}
					}
					v202 = fla((cx.fp as u64).wrapping_add(10500), 8);
					v203 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
					v204 = add_r(v167, v203);
					v205 = any(&v3);
					if v205 {
						v207 = v165.wrapping_add(a5);
						if v205 {
							if ((v207 < v38)) {
								(v165, v166, v167) = (v207, v182, v204);
								continue 'l42;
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

/// `wv_xvalue`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b93506ad80e5843(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: i64;
	let mut v97: R<2>;
	let mut v83: u32;
	let mut v90: u32;
	let mut v91: i32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v108: i32;
	let mut v105: i32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v126: R<2>;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: R<2>;
	'b3: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v27 = (a2 & 255u32);
		v29 = (a2.wrapping_shr(16u32 as u32) & 255u32);
		v30 = v24.wrapping_add(324u64);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v38 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v31.wrapping_mul(a1).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = i8024cb2387ce111b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v22, v38, v27);
		v43 = (((v22.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = i0e419b8df8be9c7b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v26, v43);
		v47 = v22.wrapping_add(((v39.wrapping_add(12u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		if ((((v48.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
			v54 = i8a634453ac9d7830(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v26, a0.wrapping_add(200u64), v44);
			v57 = v54;
			break 'b3;
		} else {
			v57 = 4294967295u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v57 != 4294967295u32)) {
			v60 = a0.wrapping_add(200u64);
			v61 = (cx.fp as u64).wrapping_add(16896);
			core::ptr::copy((v60 as u64) as *const u8, (v61 as u64) as *mut u8, 48);
			v63 = (((v61 as u64)) as *const u64).read_unaligned();
			v64 = (cx.fp as u64).wrapping_add(16920);
			v65 = (((v64 as u64)) as *const u32).read_unaligned();
			v70 = (((v63.wrapping_add((((v65.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1, a0, v70);
			v72 = 4u32.wrapping_add(v27);
			v73 = (((v30 as u64)) as *const u32).read_unaligned();
			v80 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(a1).wrapping_add(v72))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v71, v80, v29);
			v97 = splat64(v81 as u64);
			break 'b6;
		} else {
			'b11: {
				v83 = (((v30 as u64)) as *const u32).read_unaligned();
				v90 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v83.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v91 = (v90 as i32);
				v92 = (((v47 as u64)) as *const u32).read_unaligned();
				if ((((v92.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v99 = (((v47 as u64)) as *const u32).read_unaligned();
					if ((((v99.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
						v105 = v91.wrapping_neg();
						v108 = v105;
						break 'b11;
					} else {
						v108 = v91;
						break 'b11;
					}
				} else {
					v108 = v91;
					break 'b11;
				}
			}
			'b16: {
				v109 = 4u32.wrapping_add(v27);
				v110 = (((v30 as u64)) as *const u32).read_unaligned();
				v117 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v110.wrapping_mul(a1).wrapping_add(v109))) as u64))) as u64)) as *const u32).read_unaligned();
				v118 = a0.wrapping_add(200u64);
				v119 = i91c31a27c2f540f4(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v26, v118, v44);
				if ((((v117 & 2147483648u32)) != 0u32)) {
					if ((v119 != 4294967295u32)) {
						v126 = ie7513916299d2331(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a0, v118, v119, v117, v29);
						v97 = v126;
						break 'b6;
					} else {
						break 'b16;
					}
				} else {
					break 'b16;
				}
			}
			v129 = (((v47 as u64)) as *const u32).read_unaligned();
			v132 = ie7ea7cf06df96a94(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a0, splat(a1 as u32), v44, ((v129.wrapping_shr(8u32 as u32) & 255u32)), v108);
			v133 = i625e4a38be8fb51d(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a0, v26, v44, v132, v117, v29);
			v97 = v133;
			break 'b6;
		}
	}
	return v97;
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ba085bf82740365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 7] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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

/// `row_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bb352a807addd3d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v6);
			'l3: loop {
				'b9: {
					v32 = any(&v28);
					if v32 {
						v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v28);
						v42 = clt_r(splat(v29 as u32), v40);
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							v48 = lda_u64(add64(a0, splat64(24u64 as u64)), v43);
							v51 = lda_u8(add64(v48, splat64(((v29 as u64)) as u64)), v43);
							v52 = v51;
							v53 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, a1, v52);
							v54 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a2, a3, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = bsl_r(v57, lt64s(v53, v54), v30);
							v60 = orr_r(v31, v57);
							v61 = bic_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v29.wrapping_add(1u32);
								(v28, v29, v30, v31) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v34, v35) = (v60, v59);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v1, v34);
				v37 = bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
				v26 = v37;
				break 'b4;
			}
		} else {
			v24 = ic93fa7cfba560dde(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, v16, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bbda38c3d4e59f0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bc70fb99a9586e5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32, a5: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = add_r(a2, splat(12u32 as u32));
		v28 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v1, v25), 1);
		v33 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = (a5 > (0i64 as i32));
				if v38 {
					v45 = 3u32;
					break 'b6;
				} else {
					v45 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v46 = mul_r(splat(8u32 as u32), a3);
				v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v45 as u32))));
				v52 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v49), 1);
				if v38 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v59 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v56 as u32))));
				v62 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v59), 1);
				v63 = ibfcc3519b359332e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v35, a0, a1, a2, a3, v52, a4, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v35, v65);
				v67 = any(&v66);
				if v67 {
					v69 = ibfcc3519b359332e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v66, a0, a1, a2, a3, v52, a4, v52);
					v71 = bsl_r(v66, ceq_r(v69, splat(a4 as u32)), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v35, v74, splat(if true { u32::MAX } else { 0 }));
			v41 = v75;
			break 'b5;
		} else {
			v41 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bdddb32a3fcd9f2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v0: R<1>;
	let mut v16: u32;
	let mut v22: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v49: bool;
	let mut v57: bool;
	let mut v55: bool;
	let mut v60: bool;
	let mut v63: bool;
	let mut v58: i32;
	let mut v51: i32;
	let mut v70: u32;
	let mut v71: bool;
	let mut v74: bool;
	let mut v77: u32;
	let mut v75: i32;
	'b3: {
		v0 = k;
		v16 = 8u32.wrapping_mul(a2);
		v22 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v29 == 4294967295u32)) {
			v45 = 4294967295u32;
			break 'b3;
		} else {
			if ((v29.checked_div(8u32).unwrap_or(0) != a3)) {
				v45 = 4294967295u32;
				break 'b3;
			} else {
				'b14: {
					if ((a4 == 4u32)) {
						'b12: {
							v47 = (v35 == 5u32);
							if v47 {
								v57 = v47;
								break 'b12;
							} else {
								v55 = (v35 == 6u32);
								v57 = v55;
								break 'b12;
							}
						}
						v58 = (v57 as i32);
						v51 = v58;
						break 'b14;
					} else {
						'b13: {
							v49 = (a4 == 3u32);
							if v49 {
								v60 = (v35 == 0u32);
								v63 = v60;
								break 'b13;
							} else {
								v63 = v49;
								break 'b13;
							}
						}
						'b19: {
							if v63 {
								v70 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
								v71 = (v70 == 0u32);
								v74 = v71;
								break 'b19;
							} else {
								v74 = v63;
								break 'b19;
							}
						}
						v75 = (v74 as i32);
						v51 = v75;
						break 'b14;
					}
				}
				if ((v51 != 0)) {
					v77 = v29.checked_rem(8u32).unwrap_or(0);
					v45 = v77;
					break 'b3;
				} else {
					v45 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v45;
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bf2e92045ed7334(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = i65b1b5fb56c21e39(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = i3b13a440ccf36fb0(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `delta_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c386b1d07bcb946(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v11: R<1>;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: u32;
	let mut v62: bool;
	let mut v65: bool;
	let mut v68: u32;
	'b4: {
		v6 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 1]);
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v11);
			'l3: loop {
				'b7: {
					v21 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = ibf4dfd6669d5545f(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v20, v6);
						(v45, v46, v47, v48) = (v37, v17, v18, v36);
						break 'b7;
					} else {
						'b12: {
							v40 = (((v21.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
							v42 = (((v21.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							if ((v40 < v42)) {
								v54 = v40;
								break 'b12;
							} else {
								v54 = v42;
								break 'b12;
							}
						}
						'b17: {
							v55 = v18.wrapping_add(v54);
							v57 = (((v21.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v58 = (v57 == 809911634u32);
							if v58 {
								v61 = (((v21.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
								v62 = (v61 > 0u32);
								v65 = v62;
								break 'b17;
							} else {
								v65 = v58;
								break 'b17;
							}
						}
						if v65 {
							v68 = (((v21.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							(v45, v46, v47, v48) = (v20, v68, v55, v19);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v20, 4294967295u32, v55, v19);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v48, v45);
						continue 'l3;
					} else {
						(v27, v28, v29) = (v45, v47, v48);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v45, v47, v48);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v11, 0u32, v10);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `src_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c4053e424cba964(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v30: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	'b3: {
		v1 = k;
		v6 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i9136e0b9ec5ed93e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v9, a1, a2);
			v30 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((cx.fp as u64).wrapping_add(7680), 80);
				v17 = fla((cx.fp as u64).wrapping_add(7168), 4);
				v18 = fla((cx.fp as u64).wrapping_add(7424), 1);
				v19 = fla((cx.fp as u64).wrapping_add(10240), 80);
				i1698121218c4b508(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, a1, v17, v18);
				v21 = fla((cx.fp as u64).wrapping_add(29184), 80);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29184), &v1, 80);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v1, 80);
				v24 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
					v33 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v26, a0, v11, v32);
					v34 = fla((cx.fp as u64).wrapping_add(19712), 80);
					if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v26, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(31744), 80);
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(31744), &v26, 80);
					v38 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v26, v34, v32, a2);
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v6 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(8 * r))));
				v45 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v27, v16, v44, a2);
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c4ca509275b1922(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v46: u32;
	let mut v60: bool;
	let mut v66: i32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v125: R<1>;
	let mut v122: u32;
	let mut v123: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: u32;
	let mut v138: R<1>;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v142: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v139: R<1>;
	let mut v160: u32;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: u32;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v179: u32;
	let mut v180: R<1>;
	let mut v181: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v192: u64;
	let mut v193: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v425: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v429: u64;
	let mut v430: u32;
	let mut v431: i64;
	let mut v435: i64;
	let mut v433: i64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v437: u64;
	let mut v439: R<1>;
	let mut v442: u64;
	let mut v445: u64;
	let mut v241: u32;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v242: R<2>;
	let mut v244: u64;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v320: u32;
	let mut v260: u32;
	let mut v268: u32;
	let mut v321: bool;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: u64;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v287: u32;
	let mut v295: u32;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v332: u32;
	let mut v297: u64;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v344: R<2>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v376: R<1>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v394: R<1>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v403: R<1>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<1>;
	let mut v310: u32;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v417: u32;
	v14 = k;
	v46 = 0u32;
	v60 = false;
	v66 = 0i32;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (cx.fp as u64).wrapping_add(8704);
	v74 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v76 = (cx.fp as u64).wrapping_add(44544);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, a29);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v83 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, a5, a3, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v99 = a29.wrapping_sub(v83);
			v101 = ceq_r(a30, splat(0u32 as u32));
			v102 = and_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v105 = a27.wrapping_add(0u64);
					v110 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v111 = (v99 >= v110);
					if v111 {
						v125 = splat(if v111 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v122 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v123 = (v122 != 0u32);
							if v123 {
								v138 = splat(if v123 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v134 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v136 = bsl_r(v102, splat(if ((v134 != 0u32)) { u32::MAX } else { 0 }), splat(if v123 { u32::MAX } else { 0 }));
								v138 = v136;
								break 'b13;
							}
						}
						v139 = bsl_r(v102, v138, splat(if v111 { u32::MAX } else { 0 }));
						v125 = v139;
						break 'b8;
					}
				}
				v126 = v125;
				v127 = bic_r(v102, v126);
				v129 = (words1(bsl_r(v127, splat(0u32 as u32), splat(1u32 as u32)))[first(&v102) & 7] as u32);
				(((v105 as u64)) as *mut u32).write_unaligned(v129);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v116 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v117 = (v116 != 0u32);
		if v117 {
			return ;
		} else {
			'b16: {
				v142 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v90 as u64) as *const u8, (v142 as u64) as *mut u8, 24);
				v145 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v73, v145);
				v148 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v73, v148);
				v150 = (((v142 as u64)) as *const u64).read_unaligned();
				v151 = (v150 as u32);
				v153 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v155 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v153 < v155)) {
					v160 = v153;
					break 'b16;
				} else {
					v160 = v155;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v160)) {
					(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172) = (0u32, splat(v66 as u32), splat(if v60 { u32::MAX } else { 0 }), splat(if v60 { u32::MAX } else { 0 }), splat(v46 as u32), splat(v46 as u32), 4294967295u32, splat(v46 as u32), 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v173 = add_r(splat(v163 as u32), a30);
							v174 = clt_r(v173, splat(v160 as u32));
							v175 = v174;
							v176 = and_r(v14, v175);
							v177 = any(&v176);
							if v177 {
								v192 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v193 = mul_r(splat(4u32 as u32), v173);
								v198 = ld_u32((0u64.wrapping_add((v192 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v176, v193), 1);
								v199 = bsl_r(v176, v198, v164);
								v201 = bsl_r(v176, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v199.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v174);
								(v204, v205) = (v201, v199);
								break 'b25;
							} else {
								(v204, v205) = (v174, v164);
								break 'b25;
							}
						}
						'b33: {
							v206 = v204;
							v207 = and_r(v14, v206);
							v208 = any(&v207);
							if v208 {
								'b35: {
									v210 = (cx.fp as u64).wrapping_add(21004);
									v211 = (((v210 as u64)) as *const u32).read_unaligned();
									v212 = fla((cx.fp as u64).wrapping_add(24064), 12);
									v213 = (cx.fp as u64).wrapping_add(27648);
									core::ptr::copy((v73 as u64) as *const u8, (v213 as u64) as *mut u8, 176);
									if v208 {
										v241 = 0u32;
										'l34: loop {
											v242 = fla((cx.fp as u64).wrapping_add(34560), 32);
											v244 = ((v241 as u64)).wrapping_mul(8u64);
											v245 = add64(v242, splat64(v244 as u64));
											v247 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v211.wrapping_add(v241));
											{ let i = words1(iota(0)); stj_u64(v207, v247, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v244 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v260 = v241.wrapping_add(1u32);
												if v208 {
													if ((v260 < 4u32)) {
														v241 = v260;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v250 = fla((cx.fp as u64).wrapping_add(34560), 32);
									v251 = ia8a166408ae75168(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, splat(v151 as u32), v250, v212);
									v252 = bsl_r(v207, v251, splat(if false { u32::MAX } else { 0 }));
									v253 = (cx.fp as u64).wrapping_add(21008);
									v254 = (((v253 as u64)) as *const u32).read_unaligned();
									v255 = fla((cx.fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v73 as u64) as *const u8, (v213 as u64) as *mut u8, 176);
									if v208 {
										v268 = 0u32;
										'l45: loop {
											v270 = ((v268 as u64)).wrapping_mul(8u64);
											v271 = add64(v250, splat64(v270 as u64));
											v273 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v254.wrapping_add(v268));
											{ let i = words1(iota(0)); stj_u64(v207, v273, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v270 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v287 = v268.wrapping_add(1u32);
												if v208 {
													if ((v287 < 4u32)) {
														v268 = v287;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v276 = ia8a166408ae75168(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, splat(v151 as u32), v250, v255);
									v277 = bsl_r(v207, v276, v165);
									v279 = bsl_r(v207, and_r(v277, v252), splat(if false { u32::MAX } else { 0 }));
									v280 = (cx.fp as u64).wrapping_add(21012);
									v281 = (((v280 as u64)) as *const u32).read_unaligned();
									v282 = fla((cx.fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v73 as u64) as *const u8, (v213 as u64) as *mut u8, 176);
									if v208 {
										v295 = 0u32;
										'l58: loop {
											v297 = ((v295 as u64)).wrapping_mul(8u64);
											v298 = add64(v250, splat64(v297 as u64));
											v300 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v146, v173, v281.wrapping_add(v295));
											{ let i = words1(iota(0)); stj_u64(v207, v300, |j| (((cx.fp as u64).wrapping_add(34560).wrapping_add((v297 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
											if v208 {
												v310 = v295.wrapping_add(1u32);
												if v208 {
													if ((v310 < 4u32)) {
														v295 = v310;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v303 = ia8a166408ae75168(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v207, v213, splat(v151 as u32), v250, v282);
								v304 = bsl_r(v207, v303, v166);
								v306 = bsl_r(v207, and_r(v304, v279), splat(if false { u32::MAX } else { 0 }));
								(v217, v218, v219) = (v306, v277, v304);
								break 'b33;
							} else {
								(v217, v218, v219) = (splat(if false { u32::MAX } else { 0 }), v165, v166);
								break 'b33;
							}
						}
						'b42: {
							v220 = fla((cx.fp as u64).wrapping_add(26112), 8);
							v221 = v217;
							v222 = and_r(v14, v221);
							v223 = bic_r(v14, v221);
							v225 = bsl_r(v223, splat(0u32 as u32), bsl_r(v222, splat(1u32 as u32), v167));
							v226 = fla((cx.fp as u64).wrapping_add(26368), 8);
							ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v225, a30, a31, a27);
							v228 = fla((cx.fp as u64).wrapping_add(30720), 8);
							cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(30720), &v14, 8);
							cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(26368), &v14, 8);
							v233 = and_r(v204, ceq_r(v217, R([vdupq_n_u32(0); 1])));
							v234 = and_r(v14, v233);
							v235 = bic_r(v14, v233);
							v237 = bsl_r(v235, splat(4294967295u32 as u32), bsl_r(v234, v173, v168));
							v238 = idb297147ea77f04c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v237, a30, a31, a27);
							if ((v238 < v169)) {
								v320 = v238;
								break 'b42;
							} else {
								v320 = v169;
								break 'b42;
							}
						}
						'b55: {
							v321 = any(&v222);
							if v321 {
								v323 = fla((cx.fp as u64).wrapping_add(25096), 12);
								v324 = ld_u32(((cx.fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v326 = bsl_r(v222, R(core::array::from_fn(|r| vshlq_u32(v324.0[r], vdupq_n_s32(-3)))), v170);
								v329 = v326;
								break 'b55;
							} else {
								v329 = v170;
								break 'b55;
							}
						}
						'b66: {
							v330 = bsl_r(v223, splat(0u32 as u32), v329);
							v331 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v14, v330, a30, a31, a27);
							v332 = v171.wrapping_add(v331);
							if v321 {
								v334 = ld_u32(((cx.fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v336 = mul_r(splat(8u32 as u32), add_r(v172, v334));
								v339 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(0u32 as u32))));
								v341 = add64(splat64(v149 as u64), cat_w(v339, R([vdupq_n_u32(0); 1])));
								v342 = (cx.fp as u64).wrapping_add(21000);
								v343 = (((v342 as u64)) as *const u32).read_unaligned();
								v344 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v222, v146, v173, v343);
								{ let i = words1(v339); stj_u64(v222, v344, |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(1u32 as u32))));
								v351 = add64(splat64(v149 as u64), cat_w(v349, R([vdupq_n_u32(0); 1])));
								v352 = fla((cx.fp as u64).wrapping_add(24064), 12);
								v353 = ld_u32(((cx.fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words1(v349); stj_u64(v222, cat_w(v353, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(2u32 as u32))));
								v360 = add64(splat64(v149 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
								v361 = fla((cx.fp as u64).wrapping_add(24576), 12);
								v362 = ld_u32(((cx.fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words1(v358); stj_u64(v222, cat_w(v362, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(3u32 as u32))));
								v369 = add64(splat64(v149 as u64), cat_w(v367, R([vdupq_n_u32(0); 1])));
								v370 = fla((cx.fp as u64).wrapping_add(25088), 12);
								v371 = ld_u32(((cx.fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words1(v367); stj_u64(v222, cat_w(v371, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(4u32 as u32))));
								v378 = add64(splat64(v149 as u64), cat_w(v376, R([vdupq_n_u32(0); 1])));
								v379 = fla((cx.fp as u64).wrapping_add(24068), 12);
								v380 = ld_u32(((cx.fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words1(v376); stj_u64(v222, cat_w(v380, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(5u32 as u32))));
								v387 = add64(splat64(v149 as u64), cat_w(v385, R([vdupq_n_u32(0); 1])));
								v388 = fla((cx.fp as u64).wrapping_add(24072), 12);
								v389 = ld_u32(((cx.fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words1(v385); stj_u64(v222, cat_w(v389, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v394 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(6u32 as u32))));
								v396 = add64(splat64(v149 as u64), cat_w(v394, R([vdupq_n_u32(0); 1])));
								v397 = fla((cx.fp as u64).wrapping_add(24580), 12);
								v398 = ld_u32(((cx.fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words1(v394); stj_u64(v222, cat_w(v398, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v403 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v336, splat(7u32 as u32))));
								v405 = add64(splat64(v149 as u64), cat_w(v403, R([vdupq_n_u32(0); 1])));
								v406 = fla((cx.fp as u64).wrapping_add(24584), 12);
								v407 = ld_u32(((cx.fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words1(v403); stj_u64(v222, cat_w(v407, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v412 = fla((cx.fp as u64).wrapping_add(26116), 8);
						v413 = ld_u32(((cx.fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v414 = add_r(v172, v413);
						v415 = any(&v14);
						if v415 {
							v417 = v163.wrapping_add(a31);
							if v415 {
								if ((v417 < v160)) {
									(v163, v164, v165, v166, v167, v168, v169, v170, v171, v172) = (v417, v205, v218, v219, v225, v237, v320, v330, v332, v414);
									continue 'l19;
								} else {
									(v179, v180, v181) = (v320, v414, v332);
									break 'b20;
								}
							} else {
								(v179, v180, v181) = (v320, v414, v332);
								break 'b20;
							}
						} else {
							(v179, v180, v181) = (v320, v414, v332);
							break 'b20;
						}
					}
				} else {
					(v179, v180, v181) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v184 = cne_r(a30, splat(0u32 as u32));
			v185 = and_r(v14, v184);
			v186 = bic_r(v14, v185);
			v187 = any(&v186);
			if v187 {
				'b30: {
					v425 = v149.wrapping_add(336u64);
					if ((v179 != 4294967295u32)) {
						v429 = (cx.fp as u64).wrapping_add(21000);
						v430 = (((v429 as u64)) as *const u32).read_unaligned();
						v431 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v186, v146, v179, v430);
						v435 = v431;
						break 'b30;
					} else {
						v433 = (9223372036854775808u64 as i64);
						v435 = v433;
						break 'b30;
					}
				}
				(((v425 as u64)) as *mut i64).write_unaligned(v435);
				v437 = v149.wrapping_add(320u64);
				v439 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v180));
				(((v437 as u64)) as *mut u64).write_unaligned((l64(cat_w(v439, R([vdupq_n_u32(0); 1])))[last(&v186)] as u64));
				v442 = v149.wrapping_add(328u64);
				(((v442 as u64)) as *mut u64).write_unaligned((l64(cat_w(v180, R([vdupq_n_u32(0); 1])))[last(&v186)] as u64));
				v445 = v149.wrapping_add(344u64);
				(((v445 as u64)) as *mut u64).write_unaligned(((v181 as u64)));
				(((v98.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words1(v439)[last(&v186)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c7243f7690ec0d3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v45: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v50: bool;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v61: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = 4294967295u32;
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i9e8955a00d9091ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = (v32 & v33);
			(v38, v39, v40) = (v34, v7, v6);
			'l7: loop {
				'b10: {
					v45 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v38)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v45 == 0u32)) {
						v48 = orr_r(v40, v1);
						(v52, v53) = (v48, 4294967295u32);
						break 'b10;
					} else {
						v50 = id9e18a0530676d93(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, v45, a1, a2, a3);
						if v50 {
							v57 = orr_r(v40, v1);
							(v52, v53) = (v57, v45);
							break 'b10;
						} else {
							(v52, v53) = (v40, v39);
							break 'b10;
						}
					}
				}
				v54 = bic_r(v1, v52);
				v55 = any(&v54);
				if v55 {
					v61 = (v38.wrapping_add(1u32) & v33);
					if v55 {
						(v38, v39, v40) = (v61, v53, v52);
						continue 'l7;
					} else {
						v36 = v53;
						break 'b6;
					}
				} else {
					v36 = v53;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c7d28c1e83cf954(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v51: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v70: u32;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				if v30 {
					if ((0u32 < a3)) {
						(v36, v37, v38, v39, v40) = (v29, 0u32, splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
						'l9: loop {
							v41 = add64(v16, splat64(8u64 as u64));
							v43 = (2u32.wrapping_mul(v37) as u64);
							v45 = ld_u16(base_on(&v36, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v43 as u64))), ix_on(v36, a1), 1);
							v47 = bsl_r(v36, v45, v38);
							v51 = (((base_on(&v36, (a4.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v53 = cne_r(v47, splat(v51 as u32));
							v54 = and_r(v36, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v39);
							v56 = orr_r(v40, v54);
							v57 = bic_r(v36, v56);
							v58 = any(&v57);
							if v58 {
								v70 = v37.wrapping_add(1u32);
								if v58 {
									if ((v70 < a3)) {
										(v36, v37, v38, v39, v40) = (v57, v70, v47, v55, v56);
										continue 'l9;
									} else {
										(v60, v61) = (v56, v55);
										break 'b8;
									}
								} else {
									(v60, v61) = (v56, v55);
									break 'b8;
								}
							} else {
								(v60, v61) = (v56, v55);
								break 'b8;
							}
						}
					} else {
						(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v62 = bic_r(v29, v60);
			v63 = bsl_r(v62, splat(if true { u32::MAX } else { 0 }), v61);
			v34 = v63;
			break 'b5;
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `wave_filter_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c9988272b406a04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words1(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words1(v152)[first(&v58) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cdc9df2fcf8130a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14080);
		ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v16 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		v20 = (((v14.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(20736);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(22784);
		i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28416);
		i7ccc77f304018af5(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

