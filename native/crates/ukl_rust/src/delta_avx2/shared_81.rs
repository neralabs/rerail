//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `room_of_room_of_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib301b68f84520f8f(cx: Cx) {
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
	i76bde0db0e7b5f39(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib31b3461ed27d921(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i63603a72d6505629(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(a1 as u32), a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i26e8886a50b116fe(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib32066970f7e7566(cx: Cx) {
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
	i1416354cd3626546(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_guard_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib320c8ed75d3239d(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: R<1>) {
	let mut v5: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v110: R<1>;
	let mut v127: R<2>;
	let mut v131: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v190: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v200: R<1>;
	let mut v204: R<1>;
	v5 = k;
	v48 = (l64(a1)[first(&v5)] as u64);
	v50 = eq64(a1, splat64(v48 as u64));
	v51 = bic_r(v5, v50);
	v52 = any(&v51);
	if v52 {
		v55 = cne_r(a24, splat(0u32 as u32));
		v56 = and_r(v5, v55);
		v57 = bic_r(v5, v56);
		v58 = any(&v57);
		if v58 {
			v62 = fla(cx.fp as u64 + 7680, 176);
			v63 = fla(cx.fp as u64 + 13312, 176);
			if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v57, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23);
			v65 = (cx.fp as u64 + 38400);
			cpy(at((cx.fp as u64 + 13312), iota(0), 176), [(v65 as u64); 8], &v57, 176);
			cpy(at((cx.fp as u64 + 7680), iota(0), 176), at((cx.fp as u64 + 13312), iota(0), 176), &v57, 176);
			v68 = lda_u32(a1, v57);
			v69 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v57, v62, v68);
			v70 = fla(cx.fp as u64 + 19200, 32);
			zro(at((cx.fp as u64 + 19200), iota(0), 32), &v57, 32);
			v73 = lda_u32(add64(a1, splat64(16u64 as u64)), v57);
			{ let i = words1(iota(0)); stj_u32(v57, v73, |j| (((cx.fp as u64 + 19200)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v75 = fla(cx.fp as u64 + 19204, 32);
			v77 = lda_u32(add64(a1, splat64(20u64 as u64)), v57);
			{ let i = words1(iota(0)); stj_u32(v57, v77, |j| (((cx.fp as u64 + 19204)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v79 = fla(cx.fp as u64 + 19208, 32);
			v81 = lda_u32(add64(a1, splat64(24u64 as u64)), v57);
			{ let i = words1(iota(0)); stj_u32(v57, v81, |j| (((cx.fp as u64 + 19208)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v83 = fla(cx.fp as u64 + 19212, 32);
			v85 = lda_u32(add64(a1, splat64(28u64 as u64)), v57);
			{ let i = words1(iota(0)); stj_u32(v57, v85, |j| (((cx.fp as u64 + 19212)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v87 = fla(cx.fp as u64 + 19216, 32);
			v89 = lda_u32(add64(a1, splat64(32u64 as u64)), v57);
			{ let i = words1(iota(0)); stj_u32(v57, v89, |j| (((cx.fp as u64 + 19216)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v91 = fla(cx.fp as u64 + 19220, 32);
			v93 = lda_u32(add64(a1, splat64(36u64 as u64)), v57);
			{ let i = words1(iota(0)); stj_u32(v57, v93, |j| (((cx.fp as u64 + 19220)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v95 = fla(cx.fp as u64 + 19224, 32);
			v97 = lda_u32(add64(a1, splat64(40u64 as u64)), v57);
			{ let i = words1(iota(0)); stj_u32(v57, v97, |j| (((cx.fp as u64 + 19224)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v99 = fla(cx.fp as u64 + 19228, 32);
			v101 = lda_u32(add64(a1, splat64(44u64 as u64)), v57);
			{ let i = words1(iota(0)); stj_u32(v57, v101, |j| (((cx.fp as u64 + 19228)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			(v105, v106, v107) = (v57, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
			'l5: loop {
				'b10: {
					v108 = any(&v105);
					if v108 {
						v118 = lda_u32(add64(a1, splat64(4u64 as u64)), v105);
						v119 = clt_r(v106, v118);
						v122 = and_r(v119, clt_r(v106, splat(8u32 as u32)));
						v123 = and_r(v105, v122);
						v124 = any(&v123);
						if v124 {
							v127 = add64(v69, splat64(320u64 as u64));
							v131 = lda_u32(add64(v70, mul64(cat_w(v106, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v123);
							v135 = lda_u32(add64(v127, cat_w(mul_r(splat(4u32 as u32), v131), R([vdupq_n_u32(0); 1]))), v123);
							v137 = and_r(cne_r(v135, splat(0u32 as u32)), splat(1));
							v139 = lda_u32(add64(a1, splat64(8u64 as u64)), v123);
							v145 = ceq_r(v137, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v139.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v106.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
							v146 = and_r(v123, v145);
							v147 = bsl_r(v146, splat(if false { u32::MAX } else { 0 }), v107);
							v148 = bic_r(v123, v56);
							v149 = any(&v148);
							if v149 {
								v153 = bsl_r(v148, add_r(v106, splat(1u32 as u32)), v106);
								(v105, v106, v107) = (v148, v153, v147);
								continue 'l5;
							} else {
								v110 = v147;
								break 'b10;
							}
						} else {
							v110 = v107;
							break 'b10;
						}
					} else {
						v110 = v107;
						break 'b10;
					}
				}
				v111 = v110;
				v112 = and_r(v57, v111);
				v113 = orr_r(v56, v112);
				v114 = bic_r(v57, v113);
				v115 = any(&v114);
				if v115 {
					(v158, v159) = (v114, splat(0u32 as u32));
					'l15: loop {
						v160 = any(&v158);
						if v160 {
							v163 = lda_u32(add64(a1, splat64(12u64 as u64)), v158);
							v165 = clt_r(v159, v163);
							v166 = and_r(v158, v165);
							v167 = any(&v166);
							if v167 {
								(v172, v173) = (v166, splat(0u32 as u32));
								'l20: loop {
									'b25: {
										v174 = any(&v172);
										if v174 {
											v180 = clt_r(v173, splat(32u32 as u32));
											v181 = and_r(v172, v180);
											v182 = any(&v181);
											if v182 {
												v190 = add_r(add_r(mul_r(v159, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), splat(32u32 as u32)), v173);
												{ let i = words1(v190); stj_u32(v181, splat(0u32 as u32), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v195 = bic_r(v181, v113);
												v196 = any(&v195);
												if v196 {
													v200 = bsl_r(v195, add_r(v173, splat(1u32 as u32)), v173);
													(v172, v173) = (v195, v200);
													continue 'l20;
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
									v176 = bic_r(v166, v113);
									v177 = any(&v176);
									if v177 {
										v204 = bsl_r(v176, add_r(v159, splat(1u32 as u32)), v159);
										(v158, v159) = (v176, v204);
										continue 'l15;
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
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		if7fbcb8daec84afc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, v48, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24);
		return ;
	}
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib32c38882c835e2c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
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
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3491bbe27b6a619(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v24: i64;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v75: u32;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v88: u64;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v135: bool;
	let mut v142: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v198: u64;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v151: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: u64;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v216: R<1>;
	let mut v212: bool;
	let mut v177: R<1>;
	let mut v224: bool;
	let mut v217: u64;
	let mut v218: u64;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v252: bool;
	let mut v315: R<2>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v234: u64;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v226: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v328: bool;
	let mut v321: bool;
	let mut v244: R<1>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v281: R<2>;
	let mut v282: u64;
	let mut v285: R<2>;
	let mut v288: u64;
	let mut v291: R<2>;
	let mut v292: u64;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v361: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v420: u64;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v299: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v423: u32;
	let mut v446: bool;
	let mut v383: bool;
	let mut v425: u64;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v433: u32;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: i64;
	let mut v395: u64;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v475: u64;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v402: R<2>;
	let mut v486: R<2>;
	'b5: {
		v11 = k;
		v18 = false;
		v24 = 0i64;
		v39 = fla(cx.fp as u64 + 1280, 24);
		zro(at((cx.fp as u64 + 1280), iota(0), 24), &v11, 24);
		{ let i = words1(iota(0)); stj_u64(v11, splat64(a1 as u64), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v42 = fla(cx.fp as u64 + 1288, 24);
		{ let i = words1(iota(0)); stj_u32(v11, splat(a2 as u32), |j| (((cx.fp as u64 + 1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v44 = fla(cx.fp as u64 + 1292, 24);
		{ let i = words1(iota(0)); stj_u32(v11, splat(a3 as u32), |j| (((cx.fp as u64 + 1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v46 = fla(cx.fp as u64 + 1296, 24);
		{ let i = words1(iota(0)); stj_u8(v11, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v48 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
		v51 = cne_r(v48, splat(1u32 as u32));
		v52 = and_r(v11, v51);
		v53 = bic_r(v11, v52);
		v54 = any(&v53);
		if v54 {
			'b7: {
				v56 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
				v57 = v56;
				icbb1798344b2266e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, a0);
				v59 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v59)[last(&v53)] as u64));
				if v54 {
					v65 = 0u32;
					'l6: loop {
						v66 = a0.wrapping_add(80u64);
						v68 = v66.wrapping_add(((v65 as u64)));
						v69 = ib627b372fdb7fa2a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
						(((v68 as u64)) as *mut u8).write_unaligned((words1(v69)[last(&v53)] as u8));
						if v54 {
							v75 = v65.wrapping_add(1u32);
							if v54 {
								if ((v75 < 256u32)) {
									v65 = v75;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v54 {
					(v83, v84) = (0u32, splat64(v24 as u64));
					'l14: loop {
						v85 = a0.wrapping_add(336u64);
						v88 = v85.wrapping_add((((v83 as u64)).wrapping_mul(4u64)));
						v89 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
						v91 = shr64(v89, (1u64 as u32) % 64);
						v96 = bsl_w(v53, eor_r(v91, sub64(R([vdupq_n_u32(0); 2]), and_r(v89, splat64(1u64 as u64)))), v84);
						(((v88 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(v96)))[last(&v53)] as i32));
						if v54 {
							v111 = v83.wrapping_add(1u32);
							if v54 {
								if ((v111 < 256u32)) {
									(v83, v84) = (v111, v96);
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v100 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v53, v39);
			v101 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v103 = ceq_r(v101, R([vdupq_n_u32(0); 1]));
			v104 = and_r(v53, v103);
			v105 = orr_r(v52, v104);
			v106 = bic_r(v53, v105);
			v107 = any(&v106);
			if v107 {
				'b30: {
					v120 = ceq_r(v57, splat(0u32 as u32));
					v121 = and_r(v106, v120);
					v122 = bic_r(v106, v120);
					v123 = any(&v121);
					if v123 {
						v127 = lt64(splat64(64u64 as u64), v100);
						v128 = and_r(v121, v127);
						v129 = orr_r(v105, v128);
						v130 = bic_r(v121, v129);
						v131 = any(&v130);
						if v131 {
							(v139, v140, v141) = (v130, splat(0u32 as u32), splat64(v24 as u64));
							'l31: loop {
								v142 = any(&v139);
								if v142 {
									v146 = lt64(cat_w(v140, R([vdupq_n_u32(0); 1])), v100);
									v147 = and_r(v139, v146);
									v148 = any(&v147);
									if v148 {
										v151 = a0.wrapping_add(1360u64);
										v154 = add64(splat64(v151 as u64), mul64(cat_w(v140, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
										v155 = add64(v154, splat64(0u64 as u64));
										v156 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, v39);
										v158 = shr64(v156, (1u64 as u32) % 64);
										v163 = bsl_w(v147, eor_r(v158, sub64(R([vdupq_n_u32(0); 2]), and_r(v156, splat64(1u64 as u64)))), v141);
										{ let i = words1(v140); stj_u64(v147, v163, |j| ((0u64.wrapping_add((v151 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v165 = add64(v154, splat64(8u64 as u64));
										v166 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, v39);
										{ let i = words1(v140); stj_u64(v147, v166, |j| ((0u64.wrapping_add((v151 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v169 = a0.wrapping_add(16u64);
										v170 = add_r(v140, splat(1u32 as u32));
										(((v169 as u64)) as *mut u64).write_unaligned((l64(cat_w(v170, R([vdupq_n_u32(0); 1])))[last(&v147)] as u64));
										v173 = bic_r(v147, v129);
										v174 = any(&v173);
										if v174 {
											v177 = bsl_r(v173, v170, v140);
											(v139, v140, v141) = (v173, v177, v163);
											continue 'l31;
										} else {
											v134 = v129;
											break 'b30;
										}
									} else {
										v134 = v129;
										break 'b30;
									}
								} else {
									v134 = v129;
									break 'b30;
								}
							}
						} else {
							v134 = v129;
							break 'b30;
						}
					} else {
						v134 = v105;
						break 'b30;
					}
				}
				'b38: {
					v135 = any(&v122);
					if v135 {
						'b43: {
							v181 = ceq_r(v57, splat(1u32 as u32));
							v182 = and_r(v122, v181);
							v183 = bic_r(v122, v181);
							v184 = any(&v182);
							if v184 {
								'b47: {
									v198 = a0.wrapping_add(24u64);
									v199 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v182, v39);
									v201 = shr64(v199, (1u64 as u32) % 64);
									(((v198 as u64)) as *mut i64).write_unaligned((l64(eor_r(v201, sub64(R([vdupq_n_u32(0); 2]), and_r(v199, splat64(1u64 as u64)))))[last(&v182)] as i64));
									if ((!a4)) {
										(v222, v223) = (v182, splat(0u32 as u32));
										'l46: loop {
											'b57: {
												v224 = any(&v222);
												if v224 {
													v229 = clt_r(v223, splat(4096u32 as u32));
													v230 = and_r(v222, v229);
													v231 = any(&v230);
													if v231 {
														v234 = a0.wrapping_add(2384u64);
														{ let i = words1(v223); stj_u32(v230, splat(0u32 as u32), |j| ((0u64.wrapping_add((v234 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v239 = bic_r(v230, v134);
														v240 = any(&v239);
														if v240 {
															v244 = bsl_r(v239, add_r(v223, splat(1u32 as u32)), v223);
															(v222, v223) = (v239, v244);
															continue 'l46;
														} else {
															break 'b57;
														}
													} else {
														break 'b57;
													}
												} else {
													break 'b57;
												}
											}
											v226 = bic_r(v182, v134);
											v216 = v226;
											break 'b47;
										}
									} else {
										v216 = v182;
										break 'b47;
									}
								}
								v217 = a0.wrapping_add(32u64);
								v218 = a0.wrapping_add(40u64);
								if any(&v216) { (((v218 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v216) { (((v217 as u64)) as *mut u64).write_unaligned(0u64); }
								(v247, v248, v249, v250, v251) = (v216, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v134);
								'l52: loop {
									'b66: {
										v252 = any(&v247);
										if v252 {
											v260 = lt64(v248, v100);
											v261 = and_r(v247, v260);
											v262 = any(&v261);
											if v262 {
												'b80: {
													v265 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v261, v39);
													v267 = bsl_w(v261, add64(v249, v265), v249);
													v268 = lt64(splat64(0u64 as u64), v248);
													v270 = and_r(v268, eq64(v265, splat64(0u64 as u64)));
													v273 = orr_r(v270, ge64(v267, splat64(4096u64 as u64)));
													v274 = and_r(v261, v273);
													v275 = bsl_r(v274, splat(if false { u32::MAX } else { 0 }), v250);
													v276 = orr_r(v251, v274);
													v277 = bic_r(v261, v276);
													v278 = any(&v277);
													if v278 {
														v281 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v277, v39);
														v282 = a0.wrapping_add(2384u64);
														v285 = add64(splat64(v282 as u64), mul64(v267, splat64(4u64 as u64)));
														sta_u32(v285, v277, (lo::<1, 2>(v281)));
														v288 = (((v217 as u64)) as *const u64).read_unaligned();
														(((v217 as u64)) as *mut u64).write_unaligned(v288.wrapping_add(1u64));
														v291 = mul64(v281, v281);
														v292 = (((v218 as u64)) as *const u64).read_unaligned();
														(((v218 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v292 as u64), v291))[last(&v277)] as u64));
														break 'b80;
													} else {
														break 'b80;
													}
												}
												if v278 {
													v299 = bsl_w(v277, add64(v248, splat64(1u64 as u64)), v248);
													(v247, v248, v249, v250, v251) = (v277, v299, v267, v275, v276);
													continue 'l52;
												} else {
													(v254, v255) = (v276, v275);
													break 'b66;
												}
											} else {
												(v254, v255) = (v251, v250);
												break 'b66;
											}
										} else {
											(v254, v255) = (v251, v250);
											break 'b66;
										}
									}
									v256 = bic_r(v216, v254);
									v257 = any(&v256);
									if v257 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v210, v211) = (v255, v254);
										break 'b43;
									} else {
										(v210, v211) = (v255, v254);
										break 'b43;
									}
								}
							} else {
								(v210, v211) = (splat(if false { u32::MAX } else { 0 }), v134);
								break 'b43;
							}
						}
						v212 = any(&v183);
						if v212 {
							'b61: {
								v309 = ceq_r(v57, splat(2u32 as u32));
								v310 = and_r(v183, v309);
								v311 = bic_r(v183, v309);
								v312 = any(&v310);
								if v312 {
									v315 = fla(cx.fp as u64 + 2560, 24);
									cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 1280), iota(0), 24), &v310, 24);
									(v323, v324, v325, v326, v327) = (v310, splat64(0u64 as u64), splat(if v18 { u32::MAX } else { 0 }), v210, v211);
									'l60: loop {
										'b77: {
											v328 = any(&v323);
											if v328 {
												v336 = lt64(v324, v100);
												v337 = and_r(v323, v336);
												v338 = any(&v337);
												if v338 {
													v341 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, v39);
													v342 = v341;
													v343 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, v39);
													v345 = v342;
													v346 = ge64s(v345, splat64((0i64 as i64) as u64));
													v350 = bsl_r(v337, and_r(v346, lt64(v345, splat64(4294967296u64 as u64))), v325);
													v352 = ceq_r(v350, R([vdupq_n_u32(0); 1]));
													v353 = and_r(v337, v352);
													v354 = bsl_r(v353, splat(if false { u32::MAX } else { 0 }), v326);
													v355 = orr_r(v327, v353);
													v356 = bic_r(v337, v355);
													v357 = any(&v356);
													if v357 {
														v361 = bsl_w(v356, add64(v324, splat64(1u64 as u64)), v324);
														(v323, v324, v325, v326, v327) = (v356, v361, v350, v354, v355);
														continue 'l60;
													} else {
														(v330, v331) = (v355, v354);
														break 'b77;
													}
												} else {
													(v330, v331) = (v327, v326);
													break 'b77;
												}
											} else {
												(v330, v331) = (v327, v326);
												break 'b77;
											}
										}
										v332 = bic_r(v310, v330);
										v333 = any(&v332);
										if v333 {
											v364 = lt64(splat64(1024u64 as u64), v100);
											v365 = v364;
											v366 = bic_r(v332, v365);
											v367 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v370 = orr_r(v364, ceq_r(v367, R([vdupq_n_u32(0); 1])));
											v371 = and_r(v332, v370);
											v372 = bsl_r(v371, splat(if false { u32::MAX } else { 0 }), v331);
											v373 = orr_r(v330, v371);
											v374 = bic_r(v332, v373);
											v375 = any(&v374);
											if v375 {
												i86ed16562d52500d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v374, a0);
												(v381, v382) = (v374, splat64(0u64 as u64));
												'l95: loop {
													v383 = any(&v381);
													if v383 {
														v386 = lt64(v382, v100);
														v387 = and_r(v381, v386);
														v388 = any(&v387);
														if v388 {
															v391 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v387, v315);
															v392 = v391;
															v393 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v387, v315);
															v394 = (l64(v392)[first(&v387)] as i64);
															v395 = (l64(v393)[first(&v387)] as u64);
															ife6ac61744a9c5a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v387, a0, v394, v395);
															v397 = bic_r(v387, v373);
															v398 = any(&v397);
															if v398 {
																v402 = bsl_w(v397, add64(v382, splat64(1u64 as u64)), v382);
																(v381, v382) = (v397, v402);
																continue 'l95;
															} else {
																(v319, v320) = (v372, v373);
																break 'b61;
															}
														} else {
															(v319, v320) = (v372, v373);
															break 'b61;
														}
													} else {
														(v319, v320) = (v372, v373);
														break 'b61;
													}
												}
											} else {
												(v319, v320) = (v372, v373);
												break 'b61;
											}
										} else {
											(v319, v320) = (v331, v330);
											break 'b61;
										}
									}
								} else {
									(v319, v320) = (v210, v211);
									break 'b61;
								}
							}
							v321 = any(&v311);
							if v321 {
								'b87: {
									v406 = ceq_r(v57, splat(3u32 as u32));
									v407 = and_r(v311, v406);
									v408 = bic_r(v311, v406);
									v409 = any(&v407);
									if v409 {
										'b94: {
											if ((!a4)) {
												v420 = (a0 as u64);
												if v409 {
													v423 = 0u32;
													'l96: loop {
														v425 = ((v420 as u64)).wrapping_add(51536u64);
														(((v425.wrapping_add((((v423 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v409 {
															v433 = v423.wrapping_add(1u32);
															if v409 {
																if ((v433 < 8192u32)) {
																	v423 = v433;
																	continue 'l96;
																} else {
																	(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
																	break 'b94;
																}
															} else {
																(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
																break 'b94;
															}
														} else {
															(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
															break 'b94;
														}
													}
												} else {
													(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
													break 'b94;
												}
											} else {
												(v441, v442, v443, v444, v445) = (v407, splat64(0u64 as u64), splat64(0u64 as u64), v319, v320);
												break 'b94;
											}
										}
										'l94: loop {
											'b105: {
												v446 = any(&v441);
												if v446 {
													v454 = lt64(v442, v100);
													v455 = and_r(v441, v454);
													v456 = any(&v455);
													if v456 {
														'b118: {
															v459 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v455, v39);
															v461 = bsl_w(v455, add64(v443, v459), v443);
															v462 = lt64(splat64(0u64 as u64), v442);
															v464 = and_r(v462, eq64(v459, splat64(0u64 as u64)));
															v467 = orr_r(v464, ge64(v461, splat64(8192u64 as u64)));
															v468 = and_r(v455, v467);
															v469 = bsl_r(v468, splat(if false { u32::MAX } else { 0 }), v444);
															v470 = orr_r(v445, v468);
															v471 = bic_r(v455, v470);
															v472 = any(&v471);
															if v472 {
																v475 = a0.wrapping_add(51536u64);
																v478 = add64(splat64(v475 as u64), mul64(v461, splat64(4u64 as u64)));
																v479 = i8e52b72447481e56(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v471, v39);
																sta_u32(v478, v471, (lo::<1, 2>(v479)));
																break 'b118;
															} else {
																break 'b118;
															}
														}
														if v472 {
															v486 = bsl_w(v471, add64(v442, splat64(1u64 as u64)), v442);
															(v441, v442, v443, v444, v445) = (v471, v486, v461, v469, v470);
															continue 'l94;
														} else {
															(v448, v449) = (v470, v469);
															break 'b105;
														}
													} else {
														(v448, v449) = (v445, v444);
														break 'b105;
													}
												} else {
													(v448, v449) = (v445, v444);
													break 'b105;
												}
											}
											v450 = bic_r(v407, v448);
											v451 = any(&v450);
											if v451 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v415, v416) = (v449, v448);
												break 'b87;
											} else {
												(v415, v416) = (v449, v448);
												break 'b87;
											}
										}
									} else {
										(v415, v416) = (v319, v320);
										break 'b87;
									}
								}
								v417 = bsl_r(v408, splat(if false { u32::MAX } else { 0 }), v415);
								v418 = orr_r(v416, v408);
								(v187, v188) = (v418, v417);
								break 'b38;
							} else {
								(v187, v188) = (v320, v319);
								break 'b38;
							}
						} else {
							(v187, v188) = (v211, v210);
							break 'b38;
						}
					} else {
						(v187, v188) = (v134, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v189 = bic_r(v106, v187);
				v190 = cne_r(ld_u8(((cx.fp as u64 + 1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v191 = v190;
				v192 = and_r(v189, v191);
				v193 = ld_u32(((cx.fp as u64 + 1288)) as *const u8, iota(0), 24);
				v196 = bsl_r(v189, and_r(v190, ceq_r(v193, splat(a3 as u32))), v188);
				v63 = v196;
				break 'b5;
			} else {
				v63 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v63 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v63;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib3670cfea99326d0(cx: Cx) {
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
	i5a0d1bfae1813cca(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib39852826c778cce(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `k0_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib398c505c9a43621(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u64(add64(a0, splat64(16u64 as u64)), v0);
			v18 = lda_u32(add64(v13, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v19 = cat_w(v18, R([vdupq_n_u32(0); 1]));
			v23 = v19;
			break 'b3;
		} else {
			v21 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

