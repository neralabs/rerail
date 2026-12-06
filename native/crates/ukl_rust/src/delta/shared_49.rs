//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn i8f599fb1b0808a23(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v5: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v46: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v115: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v151: R<4>;
	let mut v193: R<2>;
	'b5: {
		v5 = k;
		v24 = (l64(a0)[first(&v5) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v5, v26);
		v28 = (l64(a1)[first(&v5) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v5) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v5, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v40 = 4u32.wrapping_mul(a3);
				v46 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v52 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v54 = mul_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(4u32 as u32));
				v55 = idb86b833c9d4c261(cx, fp.wrapping_add(9216), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v52[0], v52[1], v54[0], v54[1], 4u32);
				v56 = lo::<2, 4>(v55);
				v58 = { let c0: R<2> = add_r(v54, splat(4u32 as u32)); idb86b833c9d4c261(cx, fp.wrapping_add(9216), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v52[0], v52[1], c0[0], c0[1], 4u32) };
				v59 = lo::<2, 4>(v58);
				v64 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v67 = sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v64, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v54);
				v69 = clt_r(splat(4u32 as u32), v67);
				v70 = bic_r(v5, v69);
				v71 = bsl_r(v70, v67, splat(4u32 as u32));
				v73 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v75 = ceq_r(v73, splat(0u32 as u32));
				v76 = bic_r(v5, v75);
				v77 = any(&v76);
				if v77 {
					v85 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v73, splat(1u32 as u32))));
					v87 = clt_r(v85, v59);
					v88 = bic_r(v76, v87);
					v90 = { let c0: R<2> = bsl_r(v88, v59, v85); idb86b833c9d4c261(cx, fp.wrapping_add(9216), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], c0[0], c0[1], 2u32) };
					v92 = bsl_r(v76, (lo::<2, 4>(v90)), splat(0u32 as u32));
					v95 = v92;
					break 'b6;
				} else {
					v95 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v97 = add_r(v56, mul_r(splat(2u32 as u32), v73));
			v99 = clt_r(v97, v59);
			v100 = bic_r(v5, v99);
			v102 = { let c0: R<2> = bsl_r(v100, v59, v97); idb86b833c9d4c261(cx, fp.wrapping_add(9216), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], c0[0], c0[1], 2u32) };
			v103 = lo::<2, 4>(v102);
			v105 = add_r(v56, mul_r(splat(2u32 as u32), v71));
			v108 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
			(v110, v111, v112) = (v5, v95, v95);
			'l7: loop {
				'b12: {
					v113 = any(&v110);
					if v113 {
						v154 = clt_r(v111, v103);
						v155 = and_r(v110, v154);
						v156 = any(&v155);
						if v156 {
							v159 = add_r(v105, v111);
							v161 = clt_r(v159, v59);
							v162 = bic_r(v155, v161);
							v164 = { let c0: R<2> = bsl_r(v162, v59, v159); idb86b833c9d4c261(cx, fp.wrapping_add(9216), v155[0], v155[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], c0[0], c0[1], 8u32) };
							v165 = orr_r(v164, splat64(9259542123273814144u64 as u64));
							v168 = sub64(v165, and_r(v108, splat64(((!9259542123273814144u64)) as u64)));
							v170 = and_r(mvn_r(v164), v108);
							v172 = mvn_r(eor_r(v164, v108));
							v176 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v170, and_r(v172, mvn_r(v168))));
							v177 = sub_r(v103, v111);
							v179 = cge_r(v177, splat(8u32 as u32));
							v180 = bic_r(v155, v179);
							v186 = bsl_w(v180, and_r(v176, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v177), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v176);
							v187 = { let w0 = l64(v186); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
							v190 = bsl_r(v155, add_r(v112, (lo::<2, 4>(v187))), v112);
							if v156 {
								v193 = add_r(v111, splat(8u32 as u32));
								(v110, v111, v112) = (v155, v193, v190);
								continue 'l7;
							} else {
								v115 = v190;
								break 'b12;
							}
						} else {
							v115 = v112;
							break 'b12;
						}
					} else {
						v115 = v112;
						break 'b12;
					}
				}
				v120 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v122 = (v40.wrapping_add(16u32) & 31u32);
				v124 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v120.0[r], vdupq_n_s32(-(((v122 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
				v127 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v71, splat(1u32 as u32))));
				v129 = clt_r(v127, v59);
				v130 = bic_r(v5, v129);
				v132 = { let c0: R<2> = bsl_r(v130, v59, v127); idb86b833c9d4c261(cx, fp.wrapping_add(9216), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], c0[0], c0[1], 2u32) };
				v134 = add_r(v105, (lo::<2, 4>(v132)));
				v136 = add_r(v134, mul_r(v115, v124));
				v138 = clt_r(v136, v59);
				v139 = bic_r(v5, v138);
				v141 = { let c0: R<2> = bsl_r(v139, v59, v136); idb86b833c9d4c261(cx, fp.wrapping_add(9216), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], c0[0], c0[1], 8u32) };
				v143 = cge_r(v124, splat(8u32 as u32));
				v144 = bic_r(v5, v143);
				v145 = (!0u64);
				v151 = and_r(v141, bsl_w(v144, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v145 as u64)));
				v81 = v151;
				break 'b5;
			}
		} else {
			v79 = i86ee0431690e0e8f(cx, fp.wrapping_add(0), v5[0], v5[1], v24, v28, v33, a3, a4[0], a4[1]);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `ch_steps`, called.
pub(super) unsafe extern "C" fn i8f5c1ba62443df2b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	'b3: {
		v1 = k;
		v8 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
		v9 = fla((fp as u64).wrapping_add(38656), 376);
		v10 = fla((fp as u64).wrapping_add(50688), 376);
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			i16b847ef2c7bed2c(cx, fp.wrapping_add(75264), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v8[0], v8[1]);
			v18 = fla((fp as u64).wrapping_add(93184), 376);
			cpyb((fp as u64).wrapping_add(50688), (fp as u64).wrapping_add(93184), &v1, 376);
			break 'b3;
		} else {
			i907f945bd575aafa(cx, fp.wrapping_add(75264), v1[0], v1[1], v11, v8[0], v8[1]);
			v22 = fla((fp as u64).wrapping_add(93184), 376);
			cpyb((fp as u64).wrapping_add(50688), (fp as u64).wrapping_add(93184), &v1, 376);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(38656), (fp as u64).wrapping_add(50688), &v1, 376);
	v26 = fla((fp as u64).wrapping_add(38960), 376);
	stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(38960)).wrapping_add(j as u64 * 376)) as *mut u8);
	v28 = fla((fp as u64).wrapping_add(38936), 376);
	stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(38936)).wrapping_add(j as u64 * 376)) as *mut u8);
	v30 = fla((fp as u64).wrapping_add(38920), 376);
	stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(38920)).wrapping_add(j as u64 * 376)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(38928), 376);
	stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(38928)).wrapping_add(j as u64 * 376)) as *mut u8);
	v34 = fla((fp as u64).wrapping_add(62976), 4);
	v36 = fla((fp as u64).wrapping_add(7424), 4);
	v38 = fla((fp as u64).wrapping_add(19456), 376);
	cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(38656), &v1, 376);
	return ;
}

/// `sk_add_shared`, called.
pub(super) unsafe extern "C" fn i8f7b3293516a75f1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v11: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: u64;
	let mut v72: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v107: R<4>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: i64;
	let mut v88: R<4>;
	let mut v89: i64;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<4>;
	v11 = k;
	v28 = ia0078430b1838a38(cx, fp.wrapping_add(3072), v11[0], v11[1], 0u64, 0u32, a1[0], a1[1], a1[2], a1[3]);
	v30 = lo::<2, 4>(shr64(v28, (56u64 as u32) % 64));
	v32 = orr_r(shl64(v28, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v34, v35, v36) = (v11, v32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v37 = any(&v34);
			if v37 {
				v61 = eq64(and_r(v35, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v62 = and_r(v34, v61);
				v63 = any(&v62);
				if v63 {
					v67 = bsl_w(v62, shl64(v35, (1u64 as u32) % 64), v35);
					v69 = bsl_r(v62, add_r(v36, splat(1u32 as u32)), v36);
					(v34, v35, v36) = (v62, v67, v69);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v39 = add_r(v36, splat(1u32 as u32));
			i470e8eebd0aa627c(cx, fp.wrapping_add(2048), v11[0], v11[1], a0, v30[0], v30[1], v39[0], v39[1]);
			v41 = a0.wrapping_add(336u64);
			v44 = lo::<2, 4>(and_r(shr64(v28, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v47 = add64(splat64(v41 as u64), mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v50 = eq64(and_r(v28, splat64(1u64 as u64)), splat64(0u64 as u64));
			v51 = bic_r(v11, v50);
			{ let mut b = bits(&v11); if b != 0 { let _ix = words2(v44); let _ab: u64 = 0u64.wrapping_add((v41 as u64)); let xs = words2(bsl_r(v51, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			v56 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v56 == 3u64)) {
				v72 = a0.wrapping_add(51536u64);
				v73 = mul_r(v30, splat(32u32 as u32));
				v75 = clt_r(v39, splat(32u32 as u32));
				v76 = bic_r(v11, v75);
				v79 = sub_r(add_r(v73, bsl_r(v76, splat(32u32 as u32), v39)), splat(1u32 as u32));
				{ let mut b = bits(&v11); if b != 0 { let _ix = words2(v79); let _ab: u64 = 0u64.wrapping_add((v72 as u64)); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				v107 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v85 = a0.wrapping_add(2384u64);
				v86 = a0.wrapping_add(24u64);
				v87 = (((v86 as u64)) as *const i64).read_unaligned();
				v88 = sub64(a1, splat64(v87 as u64));
				v89 = (((v86 as u64)) as *const i64).read_unaligned();
				v90 = ge64s(a1, splat64(v89 as u64));
				v92 = and_r(v90, ge64s(v88, splat64((0i64 as i64) as u64)));
				v95 = and_r(v92, lt64s(v88, splat64((4096i64 as i64) as u64)));
				v96 = bic_r(v11, v95);
				v98 = bsl_r(v96, splat(4294967295u32 as u32), (lo::<2, 4>(v88)));
				v102 = { let mut b = bits(&v11); let mut o = [0; 8]; if b != 0 { let _ix = words2(v98); let _ab: u64 = 0u64.wrapping_add((v85 as u64)); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v105 = add64(mul64(splat64(2u64 as u64), cat_w(v102, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v107 = v105;
				break 'b9;
			}
		}
		return v107;
	}
}

/// `text_ascii`, called.
pub(super) unsafe extern "C" fn i8fb8db3668a670ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v46: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `rr_string`, called.
pub(super) unsafe extern "C" fn i8fc5142a94af9db7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b3: {
		v2 = k;
		v15 = fla((fp as u64).wrapping_add(4096), 4);
		zrow((fp as u64).wrapping_add(4096), &v2, 24);
		v17 = lda_u64(a0, v2);
		{ let v: R<4> = v17; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v19 = fla((fp as u64).wrapping_add(4352), 4);
		v20 = add64(a0, splat64(8u64 as u64));
		v21 = lda_u64(v20, v2);
		v22 = add64(a0, splat64(40u64 as u64));
		v23 = lda_u64(v20, v2);
		v24 = i9ffb244ac9ba8128(cx, fp.wrapping_add(6144), v2[0], v2[1], v21[0], v21[1], v21[2], v21[3], v22[0], v22[1], v22[2], v22[3], v23[0], v23[1], v23[2], v23[3], a1[0], a1[1]);
		{ let v = v24; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(4480), 4);
		v27 = lda_u64(v20, v2);
		v28 = lda_u64(v20, v2);
		v29 = if62d8a96aa4fd838(cx, fp.wrapping_add(6144), v2[0], v2[1], v27[0], v27[1], v27[2], v27[3], v22[0], v22[1], v22[2], v22[3], v28[0], v28[1], v28[2], v28[3], a1[0], a1[1]);
		{ let v = v29; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4480)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v31 = fla((fp as u64).wrapping_add(4608), 4);
		{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v2, v, |j| (((fp as u64).wrapping_add(4608)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v33 = fla((fp as u64).wrapping_add(5120), 4);
		v35 = fla((fp as u64).wrapping_add(1536), 4);
		cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(4096), &v2, 24);
		v38 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v40 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v43 = i2622886fb706ae2e(cx, fp.wrapping_add(4608), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v45 = cne_r(and_r(v43, splat(65535u32 as u32)), splat(46u32 as u32));
		v48 = orr_r(v45, clt_r(sub_r(v42, v40), splat(2u32 as u32)));
		v49 = v48;
		v50 = bic_r(v2, v49);
		v53 = lda_u8_o(add64(v38, cat_w(v40, R([vdupq_n_u32(0); 2]))), v50);
		v56 = orr_r(v48, cne_r(v53, splat((34i64 as i32) as u32)));
		v57 = v56;
		v58 = bic_r(v2, v57);
		v59 = sub_r(v42, splat(1u32 as u32));
		v62 = lda_u8_o(add64(v38, cat_w(v59, R([vdupq_n_u32(0); 2]))), v58);
		v66 = orr_r(v56, cne_r(v62, splat((34i64 as i32) as u32)));
		v67 = and_r(v2, v66);
		v68 = bic_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = fla((fp as u64).wrapping_add(2304), 24);
			zrob((fp as u64).wrapping_add(2304), &v68, 24);
			stj_u64(v68, v38, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 24)) as *mut u8);
			v74 = fla((fp as u64).wrapping_add(2312), 24);
			stj_u32(v68, add_r(v40, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(2312)).wrapping_add(j as u64 * 24)) as *mut u8);
			v77 = fla((fp as u64).wrapping_add(2316), 24);
			stj_u32(v68, v59, |j| (((fp as u64).wrapping_add(2316)).wrapping_add(j as u64 * 24)) as *mut u8);
			v79 = fla((fp as u64).wrapping_add(2320), 24);
			stj_u8(v68, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(2320)).wrapping_add(j as u64 * 24)) as *mut u8);
			cpy(l64(a2), at((fp as u64).wrapping_add(2304), iota(0), 24), &v68, 24);
			v82 = i7842ec361564a541(cx, fp.wrapping_add(3584), v68[0], v68[1], v71[0], v71[1], v71[2], v71[3]);
			v83 = bsl_r(v68, v82, splat(if false { u32::MAX } else { 0 }));
			v86 = v83;
			break 'b3;
		} else {
			v86 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v86;
}

/// `layer_kills_n`, called.
pub(super) unsafe extern "C" fn i8fce8e98a657fe2b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i7979ce97031ebdec(cx, fp.wrapping_add(3072), v15[0], v15[1], v23[0], v23[1], v23[2], v23[3]);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32_o(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i163d3be5934b6f52(cx, fp.wrapping_add(0), v1[0], v1[1], v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `probe_bound`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i8fd9b520b6361164(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v40: u64;
	let mut v41: bool;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v149: R<4>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v172: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v197: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v199: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v200: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v288: bool;
	let mut v235: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v310: R<4>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v326: R<2>;
	let mut v339: bool;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v401: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v362: bool;
	let mut v402: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v406: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v404: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v414: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v432: R<2>;
	let mut v495: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v508: R<2>;
	let mut v447: R<4>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<4>;
	let mut v456: u64;
	let mut v461: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v520: R<4>;
	let mut v521: u64;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: bool;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<4>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v543: R<2>;
	let mut v544: u32;
	let mut v545: R<2>;
	let mut v464: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v474: R<2>;
	let mut v529: R<4>;
	let mut v533: R<4>;
	let mut v546: bool;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v556: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: bool;
	let mut v548: R<2>;
	let mut v476: u32;
	let mut v564: R<4>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: u32;
	let mut v579: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v580: bool;
	let mut v589: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: bool;
	let mut v582: R<2>;
	let mut v597: R<4>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v604: R<4>;
	let mut v606: u64;
	let mut v611: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: bool;
	let mut v614: u32;
	let mut v621: R<2>;
	let mut v622: u32;
	let mut v623: R<4>;
	let mut v619: R<2>;
	let mut v624: bool;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v626: R<4>;
	let mut v647: u32;
	let mut v638: R<4>;
	let mut v640: R<4>;
	let mut v641: R<4>;
	let mut v627: R<4>;
	let mut v629: R<2>;
	let mut v644: u32;
	'b4: {
		v11 = k;
		v32 = 0u32;
		v33 = 0u64;
		v40 = 0u64;
		v41 = false;
		v42 = (l64(a0)[first(&v11) & 7] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v11, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
			(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v11, v49, splat64(v40 as u64), splat64(v40 as u64), splat64(v40 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v41 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v67 = any(&v55);
				if v67 {
					v70 = cne_r(v56, splat(4294967295u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b11: {
							v75 = fla((fp as u64).wrapping_add(768), 80);
							v76 = fla((fp as u64).wrapping_add(3328), 80);
							v77 = (l64(a0)[first(&v71) & 7] as u64);
							v79 = eq64(a0, splat64(v77 as u64));
							v80 = bic_r(v71, v79);
							v81 = any(&v80);
							if v81 {
								iad622de0e857b3e1(cx, fp.wrapping_add(9728), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], v56[0], v56[1]);
								v85 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v71, 80);
								break 'b11;
							} else {
								icca6e903cb52d6e0(cx, fp.wrapping_add(9728), v71[0], v71[1], v77, v56[0], v56[1]);
								v89 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v71, 80);
								break 'b11;
							}
						}
						cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3328), &v71, 80);
						v94 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v96 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v98 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v100 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v106 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v108 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v110 = cne_r(ld_u8(((fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v111 = bsl_w(v71, v94, v57);
						v112 = bsl_w(v71, v96, v58);
						v113 = bsl_w(v71, v98, v59);
						v114 = bsl_r(v71, v100, v60);
						v115 = bsl_r(v71, v102, v61);
						v116 = bsl_r(v71, v104, v62);
						v117 = bsl_r(v71, v106, v63);
						v118 = bsl_r(v71, v108, v64);
						v119 = bsl_r(v71, v110, v65);
						v120 = sub_r(v116, v115);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(3328), iota(0), 80), &v71, 80);
						v124 = ceq_r(v120, splat(0u32 as u32));
						v125 = and_r(v71, v124);
						v126 = bic_r(v71, v125);
						v127 = any(&v126);
						if v127 {
							'b18: {
								v129 = v119;
								v130 = and_r(v126, v129);
								v131 = any(&v130);
								if v131 {
									'b19: {
										v134 = add64(a0, splat64(304u64 as u64));
										v135 = lda_u32(v134, v130);
										v137 = cne_r(v135, splat(0u32 as u32));
										v138 = and_r(v130, v137);
										v139 = bic_r(v130, v137);
										v140 = any(&v138);
										if v140 {
											v149 = lda_u64(add64(a0, splat64(280u64 as u64)), v138);
											v157 = lda_u64(add64(v111, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v149, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v138);
											v160 = v157;
											break 'b19;
										} else {
											v160 = splat64(v33 as u64);
											break 'b19;
										}
									}
									v161 = bsl_w(v139, splat64(0u64 as u64), v160);
									v163 = eq64(v161, splat64(0u64 as u64));
									v164 = and_r(v130, v163);
									v166 = bsl_r(v164, add_r(v66, v120), v66);
									v167 = orr_r(v125, v164);
									v168 = bic_r(v130, v167);
									v169 = any(&v168);
									if v169 {
										v172 = lda_u32(add64(v111, splat64(632u64 as u64)), v168);
										v179 = mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v172, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v180 = i459e79b43a08ab1d(cx, fp.wrapping_add(9728), v168[0], v168[1], a0[0], a0[1], a0[2], a0[3], 0u32);
										v191 = lda_u32(add64(v111, add64(v161, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v180, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v172)), R([vdupq_n_u32(0); 2])))), v168);
										(v194, v195, v196) = (v168, v191, v166);
										'l26: loop {
											'b34: {
												v197 = any(&v194);
												if v197 {
													v203 = cne_r(v195, splat(0u32 as u32));
													v204 = and_r(v194, v203);
													v205 = any(&v204);
													if v205 {
														'b41: {
															v209 = sub_r(add_r(v115, v195), splat(1u32 as u32));
															v210 = lda_u32(v134, v204);
															v211 = i903fa23ba03e7611(cx, fp.wrapping_add(9728), v204[0], v204[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1], v75[2], v75[3], v209[0], v209[1], v210[0], v210[1]);
															v212 = ceq_r(v211, splat((0i64 as i32) as u32));
															v213 = v212;
															v214 = and_r(v204, v213);
															v215 = any(&v214);
															if v215 {
																v218 = i926b8c24b6eb6c5c(cx, fp.wrapping_add(9728), v214[0], v214[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1], v75[2], v75[3], v209[0], v209[1]);
																v220 = bsl_r(v214, ceq_r(v218, R([vdupq_n_u32(0); 2])), v212);
																v223 = v220;
																break 'b41;
															} else {
																v223 = v212;
																break 'b41;
															}
														}
														v224 = v223;
														v225 = and_r(v204, v224);
														v227 = bsl_r(v225, add_r(v196, splat(1u32 as u32)), v196);
														if v205 {
															v235 = lda_u32(add64(v111, add64(v179, cat_w(mul_r(splat(4u32 as u32), sub_r(v195, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v204);
															(v194, v195, v196) = (v204, v235, v227);
															continue 'l26;
														} else {
															v199 = v227;
															break 'b34;
														}
													} else {
														v199 = v196;
														break 'b34;
													}
												} else {
													v199 = v196;
													break 'b34;
												}
											}
											v200 = orr_r(v167, v168);
											(v143, v144) = (v200, v199);
											break 'b18;
										}
									} else {
										(v143, v144) = (v167, v166);
										break 'b18;
									}
								} else {
									(v143, v144) = (v125, v66);
									break 'b18;
								}
							}
							v145 = bic_r(v126, v143);
							v146 = any(&v145);
							if v146 {
								'b27: {
									v238 = add64(a0, splat64(304u64 as u64));
									v239 = lda_u32(v238, v145);
									v240 = cne_r(v239, splat(0u32 as u32));
									v241 = v240;
									v242 = and_r(v145, v241);
									v243 = any(&v242);
									if v243 {
										v246 = i904af04eaeccfc08(cx, fp.wrapping_add(9728), v242[0], v242[1], a0[0], a0[1], a0[2], a0[3], v56[0], v56[1]);
										v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 2])), v240);
										v251 = v248;
										break 'b27;
									} else {
										v251 = v240;
										break 'b27;
									}
								}
								v252 = v251;
								v253 = and_r(v145, v252);
								v254 = orr_r(v143, v253);
								v255 = bic_r(v145, v254);
								v256 = any(&v255);
								if v256 {
									v258 = ia1de0c5b491bea17(cx, fp.wrapping_add(9728), v255[0], v255[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1], v75[2], v75[3]);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = add64(a0, splat64(332u64 as u64));
									v262 = lda_u32(v261, v260);
									v263 = add64(a0, splat64(328u64 as u64));
									v264 = lda_u32(v263, v260);
									v267 = bsl_r(v260, add_r(v144, sub_r(v262, v264)), v144);
									v268 = orr_r(v254, v260);
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										v273 = lda_u32(v238, v269);
										v275 = ceq_r(v273, splat(0u32 as u32));
										v276 = and_r(v269, v275);
										v278 = bsl_r(v276, add_r(v267, v120), v267);
										v279 = orr_r(v268, v276);
										v280 = bic_r(v269, v279);
										v281 = any(&v280);
										if v281 {
											(v286, v287) = (v280, splat(0u32 as u32));
											'l42: loop {
												'b49: {
													v288 = any(&v286);
													if v288 {
														'b50: {
															v296 = lda_u32(v238, v286);
															v297 = clt_r(v287, v296);
															v299 = and_r(v297, clt_r(v287, v118));
															v300 = v299;
															v301 = and_r(v286, v300);
															v302 = any(&v301);
															if v302 {
																v307 = lda_u8(add64(v112, cat_w(v287, R([vdupq_n_u32(0); 2]))), v301);
																v308 = v307;
																v310 = lda_u64(add64(a0, splat64(280u64 as u64)), v301);
																v317 = bsl_r(v301, ceq_r(v308, and_r((lo::<2, 4>(shrv64(v310, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v299);
																v320 = v317;
																break 'b50;
															} else {
																v320 = v299;
																break 'b50;
															}
														}
														v321 = v320;
														v322 = and_r(v286, v321);
														v323 = any(&v322);
														if v323 {
															v326 = bsl_r(v322, add_r(v287, splat(1u32 as u32)), v287);
															(v286, v287) = (v322, v326);
															continue 'l42;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												}
												'b56: {
													v290 = lda_u32(v238, v280);
													v292 = ceq_r(v287, v290);
													v293 = and_r(v280, v292);
													v294 = any(&v293);
													if v294 {
														(v336, v337, v338) = (v293, v115, v116);
														'l55: loop {
															'b63: {
																v339 = any(&v336);
																if v339 {
																	v342 = clt_r(v337, v338);
																	v343 = and_r(v336, v342);
																	v344 = any(&v343);
																	if v344 {
																		v348 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v337, v338).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																		v349 = i903fa23ba03e7611(cx, fp.wrapping_add(9728), v343[0], v343[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1], v75[2], v75[3], v348[0], v348[1], v287[0], v287[1]);
																		v351 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v349.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																		v352 = and_r(v343, v351);
																		v353 = bic_r(v343, v351);
																		v355 = bsl_r(v352, add_r(v348, splat(1u32 as u32)), v337);
																		v356 = bsl_r(v353, v348, v338);
																		(v336, v337, v338) = (v343, v355, v356);
																		continue 'l55;
																	} else {
																		(v359, v360, v361) = (v293, v337, v116);
																		break 'b63;
																	}
																} else {
																	(v359, v360, v361) = (v293, v337, v116);
																	break 'b63;
																}
															}
															'l63: loop {
																'b71: {
																	v362 = any(&v359);
																	if v362 {
																		v370 = clt_r(v360, v361);
																		v371 = and_r(v359, v370);
																		v372 = any(&v371);
																		if v372 {
																			v376 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v360, v361).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
																			v377 = i903fa23ba03e7611(cx, fp.wrapping_add(9728), v371[0], v371[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1], v75[2], v75[3], v376[0], v376[1], v287[0], v287[1]);
																			v379 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v377.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
																			v380 = and_r(v371, v379);
																			v381 = bic_r(v371, v379);
																			v383 = bsl_r(v380, add_r(v376, splat(1u32 as u32)), v360);
																			v384 = bsl_r(v381, v376, v361);
																			(v359, v360, v361) = (v371, v383, v384);
																			continue 'l63;
																		} else {
																			break 'b71;
																		}
																	} else {
																		break 'b71;
																	}
																}
																v366 = bsl_r(v293, add_r(v278, sub_r(v360, v337)), v278);
																v367 = orr_r(v279, v293);
																(v331, v332) = (v367, v366);
																break 'b56;
															}
														}
													} else {
														(v331, v332) = (v279, v278);
														break 'b56;
													}
												}
												v333 = bic_r(v280, v331);
												v334 = any(&v333);
												if v334 {
													v387 = fla((fp as u64).wrapping_add(9728), 80);
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v333, 80);
													v389 = fla((fp as u64).wrapping_add(9792), 80);
													v390 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v391 = v390;
													v392 = bic_r(v333, v391);
													v393 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v395 = lda_u32(add64(v393, splat64(36u64 as u64)), v392);
													v396 = bsl_r(v392, v395, splat(0u32 as u32));
													(v399, v400, v401) = (v333, 0u32, splat(4294967295u32 as u32));
													'l64: loop {
														'b74: {
															v402 = any(&v399);
															if v402 {
																v406 = clt_r(splat(v400 as u32), v396);
																v409 = and_r(v406, ceq_r(v401, splat(4294967295u32 as u32)));
																v410 = and_r(v399, v409);
																v411 = any(&v410);
																if v411 {
																	v414 = i00d608c2da3e21ef(cx, fp.wrapping_add(9728), v410[0], v410[1], v75[0], v75[1], v75[2], v75[3], v400);
																	v416 = lda_u32(add64(v414, splat64(4u64 as u64)), v410);
																	v417 = ceq_r(v416, splat(2u32 as u32));
																	v418 = v417;
																	v419 = and_r(v410, v418);
																	v421 = lda_u32(add64(v414, splat64(0u64 as u64)), v419);
																	v422 = lda_u32(v238, v419);
																	v424 = and_r(v417, cge_r(v421, v422));
																	(v427, v428, v429) = (v410, 0u32, v424);
																	'l75: loop {
																		'b84: {
																			v430 = any(&v427);
																			if v430 {
																				v439 = lda_u32(v238, v427);
																				v442 = and_r(clt_r(splat(v428 as u32), v439), v429);
																				v443 = and_r(v427, v442);
																				v444 = any(&v443);
																				if v444 {
																					v447 = add64(v414, splat64(8u64 as u64));
																					v451 = lda_u16(add64(v447, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v443);
																					v452 = v451;
																					v454 = lda_u64(add64(a0, splat64(280u64 as u64)), v443);
																					v456 = (4u32.wrapping_mul(v428) as u64);
																					v461 = bsl_r(v443, ceq_r(v452, and_r((lo::<2, 4>(shr64(v454, (v456 as u32) % 64))), splat(15u32 as u32))), v429);
																					if v444 {
																						v464 = v428.wrapping_add(1u32);
																						(v427, v428, v429) = (v443, v464, v461);
																						continue 'l75;
																					} else {
																						v432 = v461;
																						break 'b84;
																					}
																				} else {
																					v432 = v429;
																					break 'b84;
																				}
																			} else {
																				v432 = v429;
																				break 'b84;
																			}
																		}
																		'b95: {
																			v434 = ceq_r(v432, R([vdupq_n_u32(0); 2]));
																			v435 = and_r(v410, v434);
																			v436 = bic_r(v410, v435);
																			v437 = any(&v436);
																			if v437 {
																				i2949103acaf81e5f(cx, fp.wrapping_add(9728), v436[0], v436[1], a0[0], a0[1], a0[2], a0[3], v414[0], v414[1], v414[2], v414[3]);
																				v468 = lda_u32(v261, v436);
																				v469 = lda_u32(v263, v436);
																				v471 = bsl_r(v436, sub_r(v468, v469), v401);
																				v474 = v471;
																				break 'b95;
																			} else {
																				v474 = v401;
																				break 'b95;
																			}
																		}
																		if v411 {
																			v476 = v400.wrapping_add(1u32);
																			(v399, v400, v401) = (v410, v476, v474);
																			continue 'l64;
																		} else {
																			v404 = v474;
																			break 'b74;
																		}
																	}
																} else {
																	v404 = v401;
																	break 'b74;
																}
															} else {
																v404 = v401;
																break 'b74;
															}
														}
														if v334 {
															'b87: {
																v479 = ceq_r(v404, splat(4294967295u32 as u32));
																v480 = v479;
																v481 = and_r(v333, v480);
																v482 = lda_u32(v238, v481);
																v484 = and_r(v479, ceq_r(v482, splat(1u32 as u32)));
																v486 = and_r(v484, ne64(v113, splat64(0u64 as u64)));
																v489 = and_r(v486, cne_r(v114, splat(2u32 as u32)));
																v490 = and_r(v333, v489);
																v491 = any(&v490);
																if v491 {
																	v495 = lda_u64(add64(a0, splat64(280u64 as u64)), v490);
																	v499 = { let c0: R<2> = and_r((lo::<2, 4>(shr64(v495, (0u64 as u32) % 64))), splat(15u32 as u32)); i8aa7dd17d04c52a7(cx, fp.wrapping_add(9728), v490[0], v490[1], v113[0], v113[1], v113[2], v113[3], c0[0], c0[1]) };
																	v501 = v499;
																	v503 = ne64(v501, splat64(0u64 as u64));
																	v504 = and_r(v490, v503);
																	v505 = any(&v504);
																	if v505 {
																		'b96: {
																			v518 = fla((fp as u64).wrapping_add(8192), 4);
																			v519 = i459e79b43a08ab1d(cx, fp.wrapping_add(9728), v504[0], v504[1], a0[0], a0[1], a0[2], a0[3], 0u32);
																			v520 = fla((fp as u64).wrapping_add(8448), 4);
																			v521 = (l64(v501)[first(&v504) & 7] as u64);
																			v523 = eq64(v501, splat64(v521 as u64));
																			v524 = bic_r(v504, v523);
																			v525 = any(&v524);
																			if v525 {
																				id721624ed39d7874(cx, fp.wrapping_add(9728), v504[0], v504[1], v501[0], v501[1], v501[2], v501[3], v519[0], v519[1], v519[2], v519[3]);
																				v529 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v504, 8);
																				break 'b96;
																			} else {
																				i9432231a9efc930f(cx, fp.wrapping_add(9728), v504[0], v504[1], v521, v519[0], v519[1], v519[2], v519[3]);
																				v533 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v504, 8);
																				break 'b96;
																			}
																		}
																		cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(8448), &v504, 8);
																		v537 = fla((fp as u64).wrapping_add(8320), 4);
																		v538 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v539 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																		v541 = bsl_r(v504, sub_r(v538, v539), v404);
																		v508 = v541;
																		break 'b87;
																	} else {
																		v508 = v404;
																		break 'b87;
																	}
																} else {
																	v508 = v404;
																	break 'b87;
																}
															}
															cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v333, 80);
															v510 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
															v511 = v510;
															v512 = bic_r(v333, v511);
															v513 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
															v515 = lda_u32(add64(v513, splat64(36u64 as u64)), v512);
															v516 = bsl_r(v512, v515, splat(0u32 as u32));
															(v543, v544, v545) = (v333, 0u32, v508);
															'l94: loop {
																'b103: {
																	v546 = any(&v543);
																	if v546 {
																		v556 = clt_r(splat(v544 as u32), v516);
																		v559 = and_r(v556, ceq_r(v545, splat(4294967295u32 as u32)));
																		v560 = and_r(v543, v559);
																		v561 = any(&v560);
																		if v561 {
																			v564 = i00d608c2da3e21ef(cx, fp.wrapping_add(9728), v560[0], v560[1], v75[0], v75[1], v75[2], v75[3], v544);
																			v566 = lda_u32(add64(v564, splat64(4u64 as u64)), v560);
																			v567 = ceq_r(v566, splat(0u32 as u32));
																			v568 = v567;
																			v569 = and_r(v560, v568);
																			v571 = lda_u32(add64(v564, splat64(0u64 as u64)), v569);
																			v572 = lda_u32(v238, v569);
																			v574 = and_r(v567, ceq_r(v571, v572));
																			(v577, v578, v579) = (v560, 0u32, v574);
																			'l104: loop {
																				'b109: {
																					v580 = any(&v577);
																					if v580 {
																						v589 = lda_u32(v238, v577);
																						v592 = and_r(clt_r(splat(v578 as u32), v589), v579);
																						v593 = and_r(v577, v592);
																						v594 = any(&v593);
																						if v594 {
																							v597 = add64(v564, splat64(8u64 as u64));
																							v601 = lda_u16(add64(v597, splat64(((2u32.wrapping_mul(v578) as u64)) as u64)), v593);
																							v602 = v601;
																							v604 = lda_u64(add64(a0, splat64(280u64 as u64)), v593);
																							v606 = (4u32.wrapping_mul(v578) as u64);
																							v611 = bsl_r(v593, ceq_r(v602, and_r((lo::<2, 4>(shr64(v604, (v606 as u32) % 64))), splat(15u32 as u32))), v579);
																							if v594 {
																								v614 = v578.wrapping_add(1u32);
																								(v577, v578, v579) = (v593, v614, v611);
																								continue 'l104;
																							} else {
																								v582 = v611;
																								break 'b109;
																							}
																						} else {
																							v582 = v579;
																							break 'b109;
																						}
																					} else {
																						v582 = v579;
																						break 'b109;
																					}
																				}
																				'b115: {
																					v584 = ceq_r(v582, R([vdupq_n_u32(0); 2]));
																					v585 = and_r(v560, v584);
																					v586 = bic_r(v560, v585);
																					v587 = any(&v586);
																					if v587 {
																						(v621, v622, v623) = (v586, 0u32, splat64(2611923443488327891u64 as u64));
																						'l114: loop {
																							'b122: {
																								v624 = any(&v621);
																								if v624 {
																									v631 = lda_u32(v238, v621);
																									v633 = clt_r(splat(v622 as u32), v631);
																									v634 = and_r(v621, v633);
																									v635 = any(&v634);
																									if v635 {
																										v638 = i459e79b43a08ab1d(cx, fp.wrapping_add(9728), v634[0], v634[1], a0[0], a0[1], a0[2], a0[3], v622);
																										v640 = i6a4c51a5461a99c6(cx, fp.wrapping_add(9728), v634[0], v634[1], v111[0], v111[1], v111[2], v111[3], 0u32, v623[0], v623[1], v623[2], v623[3], v638[0], v638[1], v638[2], v638[3]);
																										v641 = bsl_w(v634, v640, v623);
																										if v635 {
																											v644 = v622.wrapping_add(1u32);
																											(v621, v622, v623) = (v634, v644, v641);
																											continue 'l114;
																										} else {
																											v626 = v641;
																											break 'b122;
																										}
																									} else {
																										v626 = v623;
																										break 'b122;
																									}
																								} else {
																									v626 = v623;
																									break 'b122;
																								}
																							}
																							v627 = i4e12d612fdb87274(cx, fp.wrapping_add(9728), v586[0], v586[1], v111[0], v111[1], v111[2], v111[3], 0u32, v544, v626[0], v626[1], v626[2], v626[3]);
																							v629 = bsl_r(v586, (lo::<2, 4>(v627)), v545);
																							v619 = v629;
																							break 'b115;
																						}
																					} else {
																						v619 = v545;
																						break 'b115;
																					}
																				}
																				if v561 {
																					v647 = v544.wrapping_add(1u32);
																					(v543, v544, v545) = (v560, v647, v619);
																					continue 'l94;
																				} else {
																					v548 = v619;
																					break 'b103;
																				}
																			}
																		} else {
																			v548 = v545;
																			break 'b103;
																		}
																	} else {
																		v548 = v545;
																		break 'b103;
																	}
																}
																v550 = ceq_r(v548, splat(4294967295u32 as u32));
																v551 = bic_r(v333, v550);
																v554 = bsl_r(v333, add_r(v332, bsl_r(v551, v548, v120)), v332);
																(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v554);
																continue 'l3;
															}
														} else {
															(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v332);
															continue 'l3;
														}
													}
												} else {
													(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v332);
													continue 'l3;
												}
											}
										} else {
											(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v278);
											continue 'l3;
										}
									} else {
										(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v267);
										continue 'l3;
									}
								} else {
									(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v144);
									continue 'l3;
								}
							} else {
								(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v144);
								continue 'l3;
							}
						} else {
							(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v66);
							continue 'l3;
						}
					} else {
						v53 = v66;
						break 'b4;
					}
				} else {
					v53 = v66;
					break 'b4;
				}
			}
		} else {
			v51 = ieed940c3f5f324a6(cx, fp.wrapping_add(0), v11[0], v11[1], v42);
			v53 = v51;
			break 'b4;
		}
	}
	return v53;
}

/// `consolidate_enckeys_items_n`, called.
pub(super) unsafe extern "C" fn i8fdac0fe5f19ca66(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i5aa7c7ab235f9096(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v16 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v3[0], v3[1], v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v3[0], v3[1], v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = 2u32.wrapping_mul(v45).wrapping_mul(v47);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `wv_head_col`, called.
pub(super) unsafe extern "C" fn i8fdc2ad21ba74c08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let mut v2: R<2>;
	let mut v13: R<2>;
	let mut v20: i64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u64;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v123: R<4>;
	let mut v127: R<4>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<4>;
	let mut v179: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	'b5: {
		v2 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v2) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a4)[first(&v2) & 7] as u64);
		v45 = eq64(a4, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a5)[first(&v2) & 7] as u64);
		v50 = eq64(a5, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a6)[first(&v2) & 7] as u64);
		v55 = eq64(a6, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			'b8: {
				v60 = add64(a6, splat64(324u64 as u64));
				v61 = lda_u32(v60, v2);
				v68 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
				v70 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v2);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 2]))), v2);
				v79 = lda_u32_o(add64(a1, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
				v81 = cne_r(v79, splat(0u32 as u32));
				v82 = and_r(v2, v81);
				v83 = any(&v82);
				if v83 {
					'b9: {
						v89 = fla((fp as u64).wrapping_add(39168), 288);
						v90 = (l64(a0)[first(&v82) & 7] as u64);
						v92 = eq64(a0, splat64(v90 as u64));
						v93 = bic_r(v82, v92);
						v94 = (l64(a1)[first(&v82) & 7] as u64);
						v96 = eq64(a1, splat64(v94 as u64));
						v97 = bic_r(v82, v96);
						v98 = orr_r(v93, v97);
						v99 = (l64(a4)[first(&v82) & 7] as u64);
						v101 = eq64(a4, splat64(v99 as u64));
						v102 = bic_r(v82, v101);
						v103 = orr_r(v98, v102);
						v104 = (l64(a6)[first(&v82) & 7] as u64);
						v106 = eq64(a6, splat64(v104 as u64));
						v107 = bic_r(v82, v106);
						v108 = orr_r(v103, v107);
						v109 = (l64(a5)[first(&v82) & 7] as u64);
						v111 = eq64(a5, splat64(v109 as u64));
						v112 = bic_r(v82, v111);
						v113 = orr_r(v108, v112);
						v114 = any(&v113);
						if v114 {
							{ let c0: R<2> = splat(4294967295u32 as u32); let c1: R<2> = splat(4294967295u32 as u32); let c2: R<2> = splat(0u32 as u32); let c3: R<2> = splat(0u32 as u32); let c4: R<2> = splat(0u32 as u32); let c5: R<2> = splat(4294967295u32 as u32); iebd35e3020fbacf0(cx, fp.wrapping_add(57856), v82[0], v82[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], a5[0], a5[1], a5[2], a5[3], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], c4[0], c4[1], c5[0], c5[1]) };
							v123 = fla((fp as u64).wrapping_add(77312), 288);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(77312), &v82, 288);
							break 'b9;
						} else {
							i5f1712bafbdaa39b(cx, fp.wrapping_add(57856), v82[0], v82[1], v90, v94, v99, v104, a7[0], a7[1], v109, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
							v127 = fla((fp as u64).wrapping_add(77312), 288);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(77312), &v82, 288);
							break 'b9;
						}
					}
					v130 = fla((fp as u64).wrapping_add(48640), 4);
					v132 = fla((fp as u64).wrapping_add(9472), 288);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(39168), &v82, 288);
					v138 = { let c0: R<2> = add_r(a8, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a9)))); i2598c3cb260786ba(cx, fp.wrapping_add(30720), v82[0], v82[1], v132[0], v132[1], v132[2], v132[3], c0[0], c0[1]) };
					(v117, v118) = (v82, v138);
					break 'b8;
				} else {
					(v117, v118) = (v13, splat64(v20 as u64));
					break 'b8;
				}
			}
			v119 = bic_r(v2, v117);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v140 = lda_u32(v60, v119);
					v147 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v140, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
					v148 = fla((fp as u64).wrapping_add(18944), 176);
					v150 = lda_u64_o(add64(a5, splat64(24u64 as u64)), v119);
					v151 = fla((fp as u64).wrapping_add(24576), 176);
					v152 = (l64(a0)[first(&v119) & 7] as u64);
					v154 = eq64(a0, splat64(v152 as u64));
					v155 = bic_r(v119, v154);
					v156 = (l64(a2)[first(&v119) & 7] as u64);
					v158 = eq64(a2, splat64(v156 as u64));
					v159 = bic_r(v119, v158);
					v160 = orr_r(v155, v159);
					v161 = (l64(a3)[first(&v119) & 7] as u64);
					v163 = eq64(a3, splat64(v161 as u64));
					v164 = bic_r(v119, v163);
					v165 = orr_r(v160, v164);
					v166 = (l64(v150)[first(&v119) & 7] as u64);
					v168 = eq64(v150, splat64(v166 as u64));
					v169 = bic_r(v119, v168);
					v170 = orr_r(v165, v169);
					v171 = any(&v170);
					if v171 {
						i2a8a04c6b46861c9(cx, fp.wrapping_add(30720), v119[0], v119[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v147[0], v147[1], a3[0], a3[1], a3[2], a3[3], v150[0], v150[1], v150[2], v150[3]);
						v175 = fla((fp as u64).wrapping_add(48640), 176);
						cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(48640), &v119, 176);
						break 'b14;
					} else {
						i927bde4fc5faf25f(cx, fp.wrapping_add(30720), v119[0], v119[1], v152, v156, v147[0], v147[1], v161, v166);
						v179 = fla((fp as u64).wrapping_add(48640), 176);
						cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(48640), &v119, 176);
						break 'b14;
					}
				}
				cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(24576), &v119, 176);
				v189 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v147), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
				v190 = v189;
				v195 = { let c0: R<2> = add_r(a8, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a9)))); ic0e61c2c9562c0a9(cx, fp.wrapping_add(30720), v119[0], v119[1], a1[0], a1[1], a1[2], a1[3], v148[0], v148[1], v148[2], v148[3], v190[0], v190[1], v190[2], v190[3], a6[0], a6[1], a6[2], a6[3], a7[0], a7[1], c0[0], c0[1]) };
				v196 = bsl_w(v119, v195, v118);
				v87 = v196;
				break 'b5;
			} else {
				v87 = v118;
				break 'b5;
			}
		} else {
			v85 = id0c8bc67bae3c106(cx, fp.wrapping_add(0), v2[0], v2[1], v24, v28, v33, v38, v43, v48, v53, a7[0], a7[1], a8[0], a8[1], a9[0], a9[1]);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `killed_above`, called.
pub(super) unsafe extern "C" fn i8ffb5b614e49b020(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v12: R<4>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v22: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v53: u32;
	'b4: {
		v2 = k;
		v12 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v13 = ib9b5f83e6ab3fab8(cx, fp.wrapping_add(2048), v2[0], v2[1], v12[0], v12[1], v12[2], v12[3], a3[0], a3[1]);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 2]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, 0u32, splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = { let c0: R<4> = add64(a0, splat64((((v25 as u64)).wrapping_mul(80u64)) as u64)); i69981742fb644b38(cx, fp.wrapping_add(2048), v37[0], v37[1], c0[0], c0[1], c0[2], c0[3], v12[0], v12[1], v12[2], v12[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]) };
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v53 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v49, v53, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `wv_rhead`, called.
pub(super) unsafe extern "C" fn i9032bb3b9fc6fb28(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v16 = add64(a0, splat64(184u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32_o(add64(v17, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(v16, v27);
			v36 = lda_u32_o(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v27);
			(v39, v40) = (v27, v36);
			break 'b3;
		} else {
			(v39, v40) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = add64(a0, splat64(208u64 as u64));
				v45 = fla((fp as u64).wrapping_add(10752), 56);
				cpy(at((fp as u64).wrapping_add(10752), iota(0), 56), l64(v44), &v41, 56);
				v47 = fla((fp as u64).wrapping_add(10792), 56);
				v48 = ld_u32(((fp as u64).wrapping_add(10792)) as *const u8, iota(0), 56);
				v49 = cle_r(v48, splat(1u32 as u32));
				v50 = v49;
				v51 = bic_r(v41, v50);
				v52 = fla((fp as u64).wrapping_add(10796), 56);
				v53 = ld_u32(((fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
				v57 = ceq_r(orr_r(v49, ceq_r(v53, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
				v58 = and_r(v41, v57);
				v59 = any(&v58);
				if v59 {
					v64 = lda_u64(v16, v58);
					v70 = lda_u32_o(add64(v64, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v58);
					v71 = bsl_r(v58, v70, v40);
					v72 = orr_r(v39, v58);
					(v75, v76) = (v72, v71);
					break 'b9;
				} else {
					(v75, v76) = (v39, v40);
					break 'b9;
				}
			}
			v77 = bic_r(v41, v75);
			v78 = any(&v77);
			if v78 {
				v80 = lda_u64(v16, v77);
				v81 = iffadb4cc09f911e9(cx, fp.wrapping_add(10752), v77[0], v77[1], v80[0], v80[1], v80[2], v80[3], a1[0], a1[1], a2[0], a2[1], a3[0], a3[1]);
				v82 = bsl_r(v77, v81, v76);
				v62 = v82;
				break 'b8;
			} else {
				v62 = v76;
				break 'b8;
			}
		} else {
			v62 = v40;
			break 'b8;
		}
	}
	return v62;
}

/// `probe_cmp`, called.
pub(super) unsafe extern "C" fn i903fa23ba03e7611(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v35: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v49: R<4>;
	let mut v51: u64;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v70: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34) = (v1, 0u32, splat(v12 as u32), v6);
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v43 = clt_r(splat(v32 as u32), a3);
						v44 = and_r(v31, v43);
						v45 = any(&v44);
						if v45 {
							v49 = lda_u64(add64(a0, splat64(280u64 as u64)), v44);
							v51 = (4u32.wrapping_mul(v32) as u64);
							v55 = { let c0: R<2> = and_r((lo::<2, 4>(shr64(v49, (v51 as u32) % 64))), splat(15u32 as u32)); i38fd34070b408a98(cx, fp.wrapping_add(4608), v44[0], v44[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], c0[0], c0[1]) };
							v56 = i459e79b43a08ab1d(cx, fp.wrapping_add(4608), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], v32);
							v58 = ne64(v55, v56);
							v59 = and_r(v44, v58);
							v61 = lt64s(v55, v56);
							v62 = bic_r(v59, v61);
							v64 = bsl_r(v59, bsl_r(v62, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v33);
							v65 = orr_r(v34, v59);
							v66 = bic_r(v44, v65);
							v67 = any(&v66);
							if v67 {
								v70 = v32.wrapping_add(1u32);
								(v31, v32, v33, v34) = (v66, v70, v64, v65);
								continue 'l3;
							} else {
								(v37, v38) = (v65, v64);
								break 'b9;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b9;
						}
					} else {
						(v37, v38) = (v34, v33);
						break 'b9;
					}
				}
				v39 = bic_r(v1, v37);
				v40 = bsl_r(v39, splat((0i64 as i32) as u32), v38);
				v29 = v40;
				break 'b4;
			}
		} else {
			v27 = i9393b3756c33c21a(cx, fp.wrapping_add(0), v1[0], v1[1], v15, v19, a2[0], a2[1], a3[0], a3[1]);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `probe_may`, called.
pub(super) unsafe extern "C" fn i904af04eaeccfc08(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v56: u32;
	let mut v60: R<2>;
	let mut v65: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v86: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v111: u64;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v121: u32;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v152: R<4>;
	let mut v139: R<4>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v153: bool;
	let mut v140: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v179: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v155: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v176: u32;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = (l64(a0)[first(&v8) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = any(&v26);
		if v27 {
			v29 = iac68457e1027d9d1(cx, fp.wrapping_add(4096), v8[0], v8[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
			v30 = add64(v29, splat64(432u64 as u64));
			v32 = lda_u32(add64(v30, splat64(24u64 as u64)), v8);
			(v38, v39, v40, v41) = (v8, 0u32, v11, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v56 = 64u32.wrapping_add(v39.wrapping_mul(16u32));
							v60 = lda_u32(add64(v30, splat64(((v56.wrapping_add(4u32) as u64)) as u64)), v51);
							v65 = lda_u64(add64(v29, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v39)) as u64)) as u64)), v51);
							v68 = lda_u32(add64(v30, splat64(((v56 as u64)) as u64)), v51);
							v70 = cne_r(and_r(v68, splat(16u32 as u32)), splat(0u32 as u32));
							v71 = v70;
							v72 = and_r(v51, v71);
							v73 = add64(a0, splat64(304u64 as u64));
							v74 = lda_u32(v73, v72);
							v76 = and_r(v70, ceq_r(v60, v74));
							v78 = and_r(v76, ne64(v65, splat64(0u64 as u64)));
							(v81, v82, v83) = (v51, 0u32, v78);
							'l10: loop {
								'b15: {
									v84 = any(&v81);
									if v84 {
										v97 = and_r(clt_r(splat(v82 as u32), v60), v83);
										v98 = and_r(v81, v97);
										v99 = any(&v98);
										if v99 {
											v106 = lda_u8(add64(v30, splat64(((v56.wrapping_add(8u32).wrapping_add(v82) as u64)) as u64)), v98);
											v107 = v106;
											v109 = lda_u64(add64(a0, splat64(280u64 as u64)), v98);
											v111 = (4u32.wrapping_mul(v82) as u64);
											v116 = bsl_r(v98, ceq_r(v107, and_r((lo::<2, 4>(shr64(v109, (v111 as u32) % 64))), splat(15u32 as u32))), v83);
											v117 = bic_r(v98, v40);
											v118 = any(&v117);
											if v118 {
												v121 = v82.wrapping_add(1u32);
												(v81, v82, v83) = (v117, v121, v116);
												continue 'l10;
											} else {
												v86 = v116;
												break 'b15;
											}
										} else {
											v86 = v83;
											break 'b15;
										}
									} else {
										v86 = v83;
										break 'b15;
									}
								}
								'b22: {
									v87 = bic_r(v51, v40);
									v89 = ceq_r(v86, R([vdupq_n_u32(0); 2]));
									v90 = and_r(v87, v89);
									v91 = bic_r(v87, v90);
									v92 = bic_r(v91, v40);
									v93 = any(&v92);
									if v93 {
										'b24: {
											v124 = i459e79b43a08ab1d(cx, fp.wrapping_add(4096), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], 0u32);
											v125 = lda_u32(v73, v92);
											v127 = cgt_r(v125, splat(1u32 as u32));
											v128 = and_r(v92, v127);
											v129 = any(&v128);
											if v129 {
												(v150, v151, v152) = (v128, 0u32, splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v153 = any(&v150);
														if v153 {
															v161 = lda_u32(v73, v150);
															v163 = clt_r(splat(v151 as u32), v161);
															v164 = and_r(v150, v163);
															v165 = any(&v164);
															if v165 {
																v168 = i459e79b43a08ab1d(cx, fp.wrapping_add(4096), v164[0], v164[1], a0[0], a0[1], a0[2], a0[3], v151);
																v170 = i4037287f00aa27c2(cx, fp.wrapping_add(4096), v164[0], v164[1], 0u64, 0u32, v152[0], v152[1], v152[2], v152[3], v168[0], v168[1], v168[2], v168[3]);
																v171 = bsl_w(v164, v170, v152);
																v172 = bic_r(v164, v40);
																v173 = any(&v172);
																if v173 {
																	v176 = v151.wrapping_add(1u32);
																	(v150, v151, v152) = (v172, v176, v171);
																	continue 'l23;
																} else {
																	v155 = v171;
																	break 'b31;
																}
															} else {
																v155 = v152;
																break 'b31;
															}
														} else {
															v155 = v152;
															break 'b31;
														}
													}
													v156 = bic_r(v128, v40);
													v157 = i37a17a5977486fba(cx, fp.wrapping_add(4096), v156[0], v156[1], 0u64, 0u32, v155[0], v155[1], v155[2], v155[3], 24301u64);
													v159 = bsl_w(v156, v157, v124);
													v139 = v159;
													break 'b24;
												}
											} else {
												v139 = v124;
												break 'b24;
											}
										}
										v140 = lo::<2, 4>(v65);
										v142 = ia0078430b1838a38(cx, fp.wrapping_add(4096), v92[0], v92[1], 0u64, 0u32, v139[0], v139[1], v139[2], v139[3]);
										v143 = ieaa0508650cf061b(cx, fp.wrapping_add(4096), v92[0], v92[1], v29[0], v29[1], v29[2], v29[3], v140[0], v140[1], v142[0], v142[1], v142[2], v142[3]);
										v145 = ceq_r(v143, splat(0u32 as u32));
										v146 = and_r(v92, v145);
										v147 = bsl_r(v146, splat(if false { u32::MAX } else { 0 }), v41);
										v148 = orr_r(v40, v146);
										(v132, v133) = (v148, v147);
										break 'b22;
									} else {
										(v132, v133) = (v40, v41);
										break 'b22;
									}
								}
								v134 = bic_r(v51, v132);
								v135 = any(&v134);
								if v135 {
									v179 = v39.wrapping_add(1u32);
									(v38, v39, v40, v41) = (v134, v179, v132, v133);
									continue 'l3;
								} else {
									(v44, v45) = (v132, v133);
									break 'b9;
								}
							}
						} else {
							(v44, v45) = (v40, v41);
							break 'b9;
						}
					} else {
						(v44, v45) = (v40, v41);
						break 'b9;
					}
				}
				v46 = bic_r(v8, v44);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = ifc2538ca07c5bc15(cx, fp.wrapping_add(0), v8[0], v8[1], v23, a1[0], a1[1]);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `sk_log2_q30`, called.
pub(super) unsafe extern "C" fn i90537bfc5392206d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v5: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<2, 4>(v10)), R([vdupq_n_u32(0); 2])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<2, 4>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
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
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `packed_col`, called.
#[inline]
pub(super) unsafe extern "C" fn i905d42d9261e2d9f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `probe_none`, called.
pub(super) unsafe extern "C" fn i907f945bd575aafa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: R<4>;
	let mut v33: R<4>;
	v2 = k;
	v30 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
	v32 = fla((fp as u64).wrapping_add(17920), 376);
	v33 = add64(v32, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add(0u64), iota(0), 376), [(v30.wrapping_add(0u64) as u64); 8], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(176u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(264u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(272u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(280u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(288u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(296u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(300u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(304u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(308u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(312u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add(316u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(320u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(324u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(328u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(332u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(336u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(340u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(344u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add(352u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(360u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add(368u64)).wrapping_add(j as u64 * 376)) as *mut u8);
	return ;
}

/// `house_header_items_inner`, called.
pub(super) unsafe extern "C" fn i90c009b37b7e3d71(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `cache_commit_commit_items`'s chunk of every lane.
pub(super) unsafe fn i90fbc4afc8f36d5c(cx: Cx) {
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
	i164cb7c0bcf409db(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_rhead`, called.
pub(super) unsafe extern "C" fn i9118924706814222(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: i32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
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
					v70 = i09d176ccff67c445(cx, fp.wrapping_add(10752), v40[0], v40[1], v17, a1[0], a1[1], a2[0], a2[1], a3);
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

/// `order_passes_items_n`, called.
pub(super) unsafe extern "C" fn i914ac449fdbfcf17(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (fp as u64).wrapping_add(12032);
		iec955cecb6181907(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, a1, a2);
		v11 = (fp as u64).wrapping_add(31744);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 144);
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = ifb64803d849ff25c(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `chains_names_items`'s chunk of every lane.
pub(super) unsafe fn i91730daed44489d0(cx: Cx) {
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
	i2823279298cb7186(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

