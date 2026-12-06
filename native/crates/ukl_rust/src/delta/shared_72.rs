//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `plan_order_order_inner`, called.
pub(super) unsafe extern "C" fn id9c2dcdce5df2b52(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v10: R<2>;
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
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(28672), v10[0], v10[1]);
	v60 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(28672), v10[0], v10[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(28672), v10[0], v10[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v110 = (((v71.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v111 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v110);
					v113 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v114 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v113);
					v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v118 = (((v74.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
					if ((v118 != 0u64)) {
						v123 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
						v125 = add_r(splat(v123 as u32), mul_r(splat(4u32 as u32), v97));
						v128 = ldg_u32_o((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v106, v125), 1);
						v131 = v128;
						break 'b12;
					} else {
						v131 = v97;
						break 'b12;
					}
				}
				v132 = (fp as u64).wrapping_add(20992);
				i1d027c9476762381(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v74);
				v134 = (fp as u64).wrapping_add(44032);
				core::ptr::copy((v134 as u64) as *const u8, (v132 as u64) as *mut u8, 216);
				v137 = (((v71.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v138 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v137);
				v140 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v106[0], v106[1], v57, v140);
				v143 = (((v74.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				{ let c0: R<4> = splat64(v132 as u64); i76fd3e4b28431563(cx, fp.wrapping_add(28672), v106[0], v106[1], c0[0], c0[1], c0[2], c0[3], v111, v114, v138, v141, v131[0], v131[1], v143) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rl_col`, called.
pub(super) unsafe extern "C" fn id9ecaacede2cce2b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v17 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `clif_f16_end_stated`, called.
pub(super) unsafe extern "C" fn ida0a0fe6ba50296e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0) & 7] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i27970895fecb21bf(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v23 = i1d04251a4ae24a28(cx, fp.wrapping_add(3072), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 2u32, a3[0], a3[1]);
			v25 = add_r(v22, (lo::<2, 4>(v23)));
			v29 = v25;
			break 'b3;
		} else {
			v27 = i63abfb04fb9bc1b2(cx, fp.wrapping_add(0), v0[0], v0[1], v6, v10, v15, a3[0], a3[1]);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `sk_byte`, called.
pub(super) unsafe extern "C" fn ida0df3bf602f9a5a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: R<4>;
	let mut v6: R<2>;
	let mut v8: u8;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: u8;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v2 = k;
		v40 = fla((fp as u64).wrapping_add(0), 4);
		v41 = (fp as u64).wrapping_add(0);
		v42 = a0.wrapping_sub(v41);
		v43 = add64(v40, splat64(v42 as u64));
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u8;
		v10 = add64(v43, splat64(256u64 as u64));
		v11 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
		v13 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r))));
		v15 = cge_r(v11, v13);
		v16 = and_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v16, v, |j| (((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(512u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
			(v23, v24) = (v16, 0u8);
			break 'b3;
		} else {
			(v23, v24) = (v6, v8);
			break 'b3;
		}
	}
	'b6: {
		v25 = bic_r(v2, v23);
		v26 = any(&v25);
		if v26 {
			v28 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
			v29 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r))));
			{ let v = add_r(v29, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v25, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v42 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v34 = lda_u8_o(add64(v28, cat_w(v29, R([vdupq_n_u32(0); 2]))), v25);
			v35 = bsl_r(v25, v34, splat(v24 as u32));
			v38 = v35;
			break 'b6;
		} else {
			v38 = splat(v24 as u32);
			break 'b6;
		}
	}
	return v38;
}

/// `wv_cell`, called.
pub(super) unsafe extern "C" fn ida564feed9624599(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: i64;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v188: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: i64;
	let mut v218: bool;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v241: R<4>;
	let mut v246: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v264: R<4>;
	let mut v295: u64;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<4>;
	let mut v282: R<4>;
	let mut v289: R<2>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v278: R<2>;
	let mut v280: R<4>;
	'b5: {
		v2 = k;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = any(&v38);
		if v39 {
			v42 = ceq_r(a5, splat(0u32 as u32));
			v43 = and_r(v2, v42);
			v44 = bic_r(v2, v43);
			v45 = any(&v44);
			if v45 {
				v52 = ceq_r(a3, splat(6u32 as u32));
				v53 = and_r(v44, v52);
				v54 = add64(a1, splat64(16u64 as u64));
				v55 = lda_u64(v54, v53);
				v56 = ceq_r(a5, splat(1u32 as u32));
				v57 = v56;
				v58 = bic_r(v53, v57);
				v62 = lda_u32_o(add64(v55, cat_w(bsl_r(v58, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v64 = bsl_w(v53, cat_w(v62, R([vdupq_n_u32(0); 2])), a2);
				v65 = orr_r(v43, v53);
				v66 = bic_r(v44, v65);
				v67 = any(&v66);
				if v67 {
					'b10: {
						v70 = cle_r(a3, splat(1u32 as u32));
						v71 = ceq_r(a5, splat(2u32 as u32));
						v73 = and_r(v70, v71);
						v74 = and_r(v66, v73);
						v75 = any(&v74);
						if v75 {
							v78 = iad1b04ef3790dc38(cx, fp.wrapping_add(3584), v74[0], v74[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1]);
							v84 = lda_u32_o(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v78, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 2]))), v74);
							v86 = bsl_w(v74, cat_w(v84, R([vdupq_n_u32(0); 2])), v64);
							v87 = orr_r(v65, v74);
							(v90, v91) = (v87, v86);
							break 'b10;
						} else {
							(v90, v91) = (v65, v64);
							break 'b10;
						}
					}
					v92 = bic_r(v66, v90);
					v93 = any(&v92);
					if v93 {
						'b15: {
							v95 = ceq_r(a3, splat(0u32 as u32));
							v96 = ceq_r(a5, splat(3u32 as u32));
							v98 = and_r(v95, v96);
							v99 = and_r(v92, v98);
							v100 = any(&v99);
							if v100 {
								v103 = add64(a1, splat64(8u64 as u64));
								v104 = lda_u64(v103, v99);
								v105 = add64(a1, splat64(40u64 as u64));
								v106 = lda_u64(v103, v99);
								v107 = i1d88a58843cff76d(cx, fp.wrapping_add(2560), v99[0], v99[1], v104[0], v104[1], v104[2], v104[3], v105[0], v105[1], v105[2], v105[3], v106[0], v106[1], v106[2], v106[3], a4[0], a4[1]);
								v109 = bsl_w(v99, cat_w(v107, R([vdupq_n_u32(0); 2])), v91);
								v110 = orr_r(v90, v99);
								(v113, v114) = (v110, v109);
								break 'b15;
							} else {
								(v113, v114) = (v90, v91);
								break 'b15;
							}
						}
						v115 = bic_r(v92, v113);
						v116 = any(&v115);
						if v116 {
							'b20: {
								v120 = and_r(v95, ceq_r(a5, splat(4u32 as u32)));
								v121 = and_r(v115, v120);
								v122 = any(&v121);
								if v122 {
									v125 = add64(a1, splat64(8u64 as u64));
									v126 = lda_u64(v125, v121);
									v127 = add64(a1, splat64(40u64 as u64));
									v128 = lda_u64(v125, v121);
									v129 = i471f7b16f685b1b7(cx, fp.wrapping_add(2560), v121[0], v121[1], v126[0], v126[1], v126[2], v126[3], v127[0], v127[1], v127[2], v127[3], v128[0], v128[1], v128[2], v128[3], a4[0], a4[1]);
									v131 = bsl_w(v121, cat_w(v129, R([vdupq_n_u32(0); 2])), v114);
									v132 = orr_r(v113, v121);
									(v135, v136) = (v132, v131);
									break 'b20;
								} else {
									(v135, v136) = (v113, v114);
									break 'b20;
								}
							}
							v137 = bic_r(v115, v135);
							v138 = any(&v137);
							if v138 {
								'b25: {
									v140 = ceq_r(a3, splat(2u32 as u32));
									v141 = ceq_r(a3, splat(3u32 as u32));
									v144 = and_r(orr_r(v140, v141), v56);
									v145 = and_r(v137, v144);
									v146 = any(&v145);
									if v146 {
										v149 = add64(a1, splat64(8u64 as u64));
										v150 = lda_u64(v149, v145);
										v151 = add64(a1, splat64(40u64 as u64));
										v152 = lda_u64(v149, v145);
										v153 = ic525c175bf8fb366(cx, fp.wrapping_add(4096), v145[0], v145[1], v150[0], v150[1], v150[2], v150[3], v151[0], v151[1], v151[2], v151[3], v152[0], v152[1], v152[2], v152[3], a4[0], a4[1]);
										v155 = ceq_r(v153, splat(4294967295u32 as u32));
										v156 = bic_r(v145, v155);
										v157 = bsl_r(v156, v153, splat(4294967295u32 as u32));
										v159 = ceq_r(v157, splat(4294967295u32 as u32));
										v160 = bic_r(v145, v159);
										v161 = ((-1i64 as i32) as i64);
										v164 = bsl_w(v145, bsl_w(v160, cat_w(v157, R([vdupq_n_u32(0); 2])), splat64(v161 as u64)), v136);
										v165 = orr_r(v135, v145);
										(v168, v169) = (v165, v164);
										break 'b25;
									} else {
										(v168, v169) = (v135, v136);
										break 'b25;
									}
								}
								v170 = bic_r(v137, v168);
								v171 = any(&v170);
								if v171 {
									'b30: {
										v174 = and_r(v140, v71);
										v175 = and_r(v170, v174);
										v176 = any(&v175);
										if v176 {
											v179 = iad1b04ef3790dc38(cx, fp.wrapping_add(3584), v175[0], v175[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1]);
											v188 = lda_u32_o(add64(a0, cat_w(add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v179, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))))), R([vdupq_n_u32(0); 2]))), v175);
											v190 = bsl_w(v175, cat_w(v188, R([vdupq_n_u32(0); 2])), v169);
											v191 = orr_r(v168, v175);
											(v194, v195) = (v191, v190);
											break 'b30;
										} else {
											(v194, v195) = (v168, v169);
											break 'b30;
										}
									}
									v196 = bic_r(v170, v194);
									v197 = any(&v196);
									if v197 {
										'b37: {
											v200 = and_r(v141, v96);
											v201 = and_r(v196, v200);
											v202 = any(&v201);
											if v202 {
												'b38: {
													v205 = add64(a1, splat64(8u64 as u64));
													v206 = lda_u64(v205, v201);
													v207 = add64(a1, splat64(40u64 as u64));
													v208 = lda_u64(v205, v201);
													v209 = ic525c175bf8fb366(cx, fp.wrapping_add(4096), v201[0], v201[1], v206[0], v206[1], v206[2], v206[3], v207[0], v207[1], v207[2], v207[3], v208[0], v208[1], v208[2], v208[3], a4[0], a4[1]);
													v211 = ceq_r(v209, splat(4294967295u32 as u32));
													v212 = bic_r(v201, v211);
													v213 = bsl_r(v212, v209, splat(4294967295u32 as u32));
													v215 = ceq_r(v213, splat(4294967295u32 as u32));
													v216 = bic_r(v201, v215);
													v217 = ((-1i64 as i32) as i64);
													v218 = any(&v216);
													if v218 {
														v226 = ib9e6ddc9046a05e6(cx, fp.wrapping_add(2560), v216[0], v216[1], a1[0], a1[1], a1[2], a1[3], v213[0], v213[1], a4[0], a4[1]);
														v227 = bsl_w(v216, v226, splat64(v217 as u64));
														v230 = v227;
														break 'b38;
													} else {
														v230 = splat64(v217 as u64);
														break 'b38;
													}
												}
												v231 = bsl_w(v201, v230, v195);
												v232 = orr_r(v194, v201);
												(v221, v222) = (v232, v231);
												break 'b37;
											} else {
												(v221, v222) = (v194, v195);
												break 'b37;
											}
										}
										v223 = bic_r(v196, v221);
										v224 = any(&v223);
										if v224 {
											'b43: {
												v236 = and_r(ceq_r(a3, splat(4u32 as u32)), v71);
												v237 = and_r(v223, v236);
												v238 = any(&v237);
												if v238 {
													v241 = lda_u64(v54, v237);
													v246 = lda_u32_o(add64(v241, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v237);
													v248 = bsl_w(v237, cat_w(v246, R([vdupq_n_u32(0); 2])), v222);
													v249 = orr_r(v221, v237);
													(v252, v253) = (v249, v248);
													break 'b43;
												} else {
													(v252, v253) = (v221, v222);
													break 'b43;
												}
											}
											v254 = bic_r(v223, v252);
											v255 = any(&v254);
											if v255 {
												'b50: {
													v259 = and_r(ceq_r(a3, splat(5u32 as u32)), v71);
													v260 = and_r(v254, v259);
													v261 = any(&v260);
													if v261 {
														v264 = fla((fp as u64).wrapping_add(1536), 4);
														v295 = (fp as u64).wrapping_add(1536);
														{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v260, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v260, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
														v266 = i066482ec4dafb6ba(cx, fp.wrapping_add(2560), v260[0], v260[1], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], v295);
														v267 = v266;
														v268 = and_r(v260, v267);
														v269 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
														v270 = bsl_w(v268, v269, v253);
														v271 = orr_r(v252, v268);
														v272 = bic_r(v260, v271);
														v273 = any(&v272);
														if v273 {
															v282 = lda_u64(v54, v272);
															v289 = lda_u32_o(add64(v282, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v272);
															v291 = bsl_w(v272, cat_w(v289, R([vdupq_n_u32(0); 2])), v270);
															v292 = orr_r(v271, v272);
															(v276, v277) = (v292, v291);
															break 'b50;
														} else {
															(v276, v277) = (v271, v270);
															break 'b50;
														}
													} else {
														(v276, v277) = (v252, v253);
														break 'b50;
													}
												}
												v278 = bic_r(v254, v276);
												v280 = bsl_w(v278, cat_w(a4, R([vdupq_n_u32(0); 2])), v277);
												v49 = v280;
												break 'b5;
											} else {
												v49 = v253;
												break 'b5;
											}
										} else {
											v49 = v222;
											break 'b5;
										}
									} else {
										v49 = v195;
										break 'b5;
									}
								} else {
									v49 = v169;
									break 'b5;
								}
							} else {
								v49 = v136;
								break 'b5;
							}
						} else {
							v49 = v114;
							break 'b5;
						}
					} else {
						v49 = v91;
						break 'b5;
					}
				} else {
					v49 = v64;
					break 'b5;
				}
			} else {
				v49 = a2;
				break 'b5;
			}
		} else {
			v47 = iac4f0239e0cdc2b4(cx, fp.wrapping_add(0), v2[0], v2[1], v30, v34, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1]);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `wv_same`, called.
pub(super) unsafe extern "C" fn ida83e8424a9667e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v21: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v51: u32;
	let mut v57: bool;
	let mut v52: i64;
	let mut v53: i64;
	let mut v54: bool;
	let mut v55: bool;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v74: bool;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v21.wrapping_mul(a10).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = i5a7dd0a10ca1badc(cx, fp.wrapping_add(11776), v1[0], v1[1], a1, v28, a11);
		v30 = i61940ccca2b2bf79(cx, fp.wrapping_add(11776), v1[0], v1[1], a1, a4, a6, a10, a11, a12);
		v31 = (v30 == a9);
		if v31 {
			v36 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v40 = (((a1.wrapping_add(((a8.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = (v36 == v40);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v31;
			break 'b3;
		}
	}
	'b6: {
		v47 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		v49 = (0u32 < v48);
		if v49 {
			v61 = v44;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	'b10: {
		if v61 {
			v51 = 0u32;
			'l9: loop {
				v52 = ic64b155694b565ab(cx, fp.wrapping_add(11776), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a7, a8, v51);
				v53 = ic64b155694b565ab(cx, fp.wrapping_add(11776), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a10, v29, v51);
				v54 = (v52 == v53);
				v55 = any(&v1);
				if v55 {
					v65 = v51.wrapping_add(1u32);
					if v55 {
						'b17: {
							v68 = (((v47 as u64)) as *const u32).read_unaligned();
							v69 = (v65 < v68);
							if v69 {
								v74 = v54;
								break 'b17;
							} else {
								v74 = v69;
								break 'b17;
							}
						}
						if v74 {
							v51 = v65;
							continue 'l9;
						} else {
							v57 = v54;
							break 'b10;
						}
					} else {
						v57 = v54;
						break 'b10;
					}
				} else {
					v57 = v54;
					break 'b10;
				}
			}
		} else {
			v57 = v44;
			break 'b10;
		}
	}
	return v57;
}

/// `merge_places_inner`, called.
pub(super) unsafe extern "C" fn idaace38214589e63(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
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
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v214: R<4>;
	let mut v217: R<2>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(128000), v6[0], v6[1]);
	v59 = (fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(128000), v6[0], v6[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(128000), v6[0], v6[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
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
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = fla((fp as u64).wrapping_add(26880), 216);
					i0af362d58cc18dd0(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v70, v73, false);
					v111 = fla((fp as u64).wrapping_add(147968), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(147968), &v105, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(147968), &v105, 216);
					v115 = ld_u64(((fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ifb64803d849ff25c(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v120);
					v122 = fla((fp as u64).wrapping_add(35840), 64);
					ifbf70b6a1abee7b5(cx, fp.wrapping_add(128000), v105[0], v105[1], v121, v117[0], v117[1]);
					v124 = fla((fp as u64).wrapping_add(131072), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(131072), &v105, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(131072), &v105, 64);
					v128 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = ifb64803d849ff25c(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v129);
					v131 = fla((fp as u64).wrapping_add(38144), 104);
					v133 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = ifb64803d849ff25c(cx, fp.wrapping_add(128000), v105[0], v105[1], v56, v133);
					v135 = fla((fp as u64).wrapping_add(128000), 64);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v137 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v139 = lda_u32_o(add64(v137, splat64(4u64 as u64)), v105);
					v140 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v134 as u64); i6cfc0740840fd7e8(cx, fp.wrapping_add(128000), v105[0], v105[1], c0[0], c0[1], c0[2], c0[3], v108[0], v108[1], v108[2], v108[3], v139[0], v139[1]) };
					v142 = fla((fp as u64).wrapping_add(154112), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(154112), &v105, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(154112), &v105, 104);
					v146 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v148 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					v150 = lda_u32_o(add64(v128, splat64(36u64 as u64)), v105);
					v152 = cne_r(v150, splat(0u32 as u32));
					v153 = bic_r(v105, v152);
					v154 = bsl_r(v153, v146, v148);
					v155 = i0a29032f14c1f890(cx, fp.wrapping_add(128000), v105[0], v105[1], v115[0], v115[1], v115[2], v115[3]);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v157 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v159 = lda_u32_o(add64(v157, splat64(4u64 as u64)), v105);
					v162 = clt_r(v96, mul_r(v155, v159));
					v163 = and_r(v105, v162);
					v164 = any(&v163);
					if v164 {
						v167 = fla((fp as u64).wrapping_add(45056), 480);
						{ let c0: R<4> = splat64(v130 as u64); i54bf2d5bc35c72bc(cx, fp.wrapping_add(128000), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
						v169 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(165376), &v163, 480);
						{ let c0: R<4> = splat64(v130 as u64); i6bb8cc8f19afe138(cx, fp.wrapping_add(128000), v163[0], v163[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v167[0], v167[1], v167[2], v167[3], v96[0], v96[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v175 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v177 = lda_u32_o(add64(v175, splat64(0u64 as u64)), v105);
					v179 = clt_r(v96, v177);
					v180 = and_r(v105, v179);
					v181 = any(&v180);
					if v181 {
						{ let c0: R<4> = splat64(v130 as u64); i7800e62e9ca14edc(cx, fp.wrapping_add(128000), v180[0], v180[1], v108[0], v108[1], v108[2], v108[3], v118[0], v118[1], v118[2], v118[3], c0[0], c0[1], c0[2], c0[3], v96[0], v96[1]) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v186 = fla((fp as u64).wrapping_add(60416), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
					v188 = fla((fp as u64).wrapping_add(143872), 216);
					cpyb((fp as u64).wrapping_add(60416), (fp as u64).wrapping_add(143872), &v105, 216);
					v190 = ld_u32(((fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
					v191 = fla((fp as u64).wrapping_add(67328), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
					cpyb((fp as u64).wrapping_add(67328), (fp as u64).wrapping_add(143872), &v105, 216);
					v195 = ld_u32(((fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v196 = add_r(v190, v195);
					cpyb((fp as u64).wrapping_add(128000), (fp as u64).wrapping_add(33792), &v105, 64);
					v198 = ld_u64(((fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
					v200 = lda_u32_o(add64(v198, splat64(4u64 as u64)), v105);
					v203 = clt_r(v96, mul_r(v196, v200));
					v204 = and_r(v105, v203);
					v205 = any(&v204);
					if v205 {
						v207 = fla((fp as u64).wrapping_add(74240), 480);
						{ let c0: R<4> = splat64(v130 as u64); i54bf2d5bc35c72bc(cx, fp.wrapping_add(128000), v204[0], v204[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
						v209 = fla((fp as u64).wrapping_add(165376), 480);
						cpyb((fp as u64).wrapping_add(74240), (fp as u64).wrapping_add(165376), &v204, 480);
						{ let c0: R<4> = splat64(v130 as u64); i64ce11206e0fbf03(cx, fp.wrapping_add(128000), v204[0], v204[1], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v207[0], v207[1], v207[2], v207[3], v154[0], v154[1], v96[0], v96[1]) };
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v214 = fla((fp as u64).wrapping_add(89600), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
				cpyb((fp as u64).wrapping_add(89600), (fp as u64).wrapping_add(143872), &v105, 216);
				v217 = ld_u32(((fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
				v218 = fla((fp as u64).wrapping_add(96512), 480);
				{ let c0: R<4> = splat64(v130 as u64); i54bf2d5bc35c72bc(cx, fp.wrapping_add(128000), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
				v220 = fla((fp as u64).wrapping_add(165376), 480);
				cpyb((fp as u64).wrapping_add(96512), (fp as u64).wrapping_add(165376), &v105, 480);
				v223 = ld_u32(((fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v227 = clt_r(v96, mul_r(v217, add_r(v223, splat(1u32 as u32))));
				v228 = and_r(v105, v227);
				v229 = any(&v228);
				if v229 {
					v231 = fla((fp as u64).wrapping_add(111872), 480);
					{ let c0: R<4> = splat64(v130 as u64); i54bf2d5bc35c72bc(cx, fp.wrapping_add(128000), v228[0], v228[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
					cpyb((fp as u64).wrapping_add(111872), (fp as u64).wrapping_add(165376), &v228, 480);
					{ let c0: R<4> = splat64(v130 as u64); id1581c60b56a87c8(cx, fp.wrapping_add(128000), v228[0], v228[1], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v231[0], v231[1], v231[2], v231[3], v154[0], v154[1], v96[0], v96[1]) };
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

/// `delta_start`, called.
pub(super) unsafe extern "C" fn idab28cb0c1615024(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = i7dded5eff5cf47b4(cx, fp.wrapping_add(7168), v38[0], v38[1], a0[0], a0[1], a0[2], a0[3], v27[0], v27[1]);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = i53756064951ef786(cx, fp.wrapping_add(7168), v48[0], v48[1], v42[0], v42[1], v42[2], v42[3]);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = ibe2633ba4b0080d2(cx, fp.wrapping_add(0), v6[0], v6[1], v15, a1[0], a1[1]);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wv_find`, called.
pub(super) unsafe extern "C" fn idb06ab7470f05ab1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: u32;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v39: u32;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = ib850a31faf348a2d(cx, fp.wrapping_add(11776), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = (v25 & v24);
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32) = (v26, v17, 0u32, v21);
			'l3: loop {
				'b7: {
					v39 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 == 0u32)) {
						v49 = orr_r(v30, v1);
						(v54, v55, v56) = (v49, v29, 4294967295u32);
						break 'b7;
					} else {
						v52 = ida83e8424a9667e1(cx, fp.wrapping_add(11776), v1[0], v1[1], a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, v39.wrapping_sub(1u32), a11, a12);
						if v52 {
							v60 = orr_r(v30, v1);
							(v54, v55, v56) = (v60, v29, v29);
							break 'b7;
						} else {
							v63 = (v29.wrapping_add(1u32) & v24);
							(v54, v55, v56) = (v30, v63, v32);
							break 'b7;
						}
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v65 = v31.wrapping_add(1u32);
					if v58 {
						if ((v65 <= v24)) {
							(v29, v30, v31, v32) = (v55, v54, v65, v56);
							continue 'l3;
						} else {
							(v42, v43) = (v54, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v54, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v54, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v17, v21);
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return (if any(&v44) { 4294967295u32 } else { v43 });
}

/// `clif_f16_number`, called.
pub(super) unsafe extern "C" fn idb0ec5361e439d7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i9a43700f62befa2c(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = ia8e0026196548ce1(cx, fp.wrapping_add(4608), v2[0], v2[1], a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = icdc109c49a53ca03(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_ranks_inner`, called.
pub(super) unsafe extern "C" fn idb2c511391d2ba53(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<4>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v179: R<4>;
	let mut v248: u64;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v222: R<4>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(98304), v6[0], v6[1]);
	v56 = (fp as u64).wrapping_add(115200);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(98304), v6[0], v6[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(98304), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = fla((fp as u64).wrapping_add(19968), 216);
					v106 = fla((fp as u64).wrapping_add(26880), 216);
					i0af362d58cc18dd0(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v67, v70, true);
					v108 = fla((fp as u64).wrapping_add(118272), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(118272), &v102, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(118272), &v102, 216);
					v112 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = fla((fp as u64).wrapping_add(33792), 64);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v115);
					v117 = fla((fp as u64).wrapping_add(35840), 64);
					ifbf70b6a1abee7b5(cx, fp.wrapping_add(98304), v102[0], v102[1], v116, v112[0], v112[1]);
					v119 = fla((fp as u64).wrapping_add(101376), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(101376), &v102, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(101376), &v102, 64);
					v123 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v125 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v126);
					v128 = fla((fp as u64).wrapping_add(38144), 104);
					v130 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = ifb64803d849ff25c(cx, fp.wrapping_add(98304), v102[0], v102[1], v53, v130);
					v132 = fla((fp as u64).wrapping_add(98304), 64);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
					v134 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v136 = lda_u32_o(add64(v134, splat64(4u64 as u64)), v102);
					v137 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v131 as u64); i6cfc0740840fd7e8(cx, fp.wrapping_add(98304), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], v105[0], v105[1], v105[2], v105[3], v136[0], v136[1]) };
					v139 = fla((fp as u64).wrapping_add(124416), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(124416), &v102, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(124416), &v102, 104);
					v143 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v145 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v147 = lda_u32_o(add64(v123, splat64(20u64 as u64)), v102);
					v149 = clt_r(v93, v147);
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						{ let c0: R<4> = splat64(v127 as u64); i5f3f7e3eda1c1c9e(cx, fp.wrapping_add(98304), v150[0], v150[1], v105[0], v105[1], v105[2], v105[3], v113[0], v113[1], v113[2], v113[3], v128[0], v128[1], v128[2], v128[3], c0[0], c0[1], c0[2], c0[3], v93[0], v93[1]) };
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
					v158 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v160 = lda_u32_o(add64(v158, splat64(0u64 as u64)), v102);
					v162 = clt_r(v93, v160);
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v163, 64);
						v167 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(98328), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(98328)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(98348), 64);
						v171 = ld_u32(((fp as u64).wrapping_add(98348)) as *const u8, iota(0), 64);
						v172 = fla((fp as u64).wrapping_add(100864), 4);
						{ let v: R<4> = v167; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v169; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v171; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v163, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v179 = fla((fp as u64).wrapping_add(44800), 4);
						v248 = (fp as u64).wrapping_add(44800);
						cpyw((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(100864), &v163, 16);
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v163, 64);
						v182 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v184 = lda_u32_o(add64(v182, splat64(0u64 as u64)), v163);
						v185 = id1062abffa704353(cx, fp.wrapping_add(98304), v163[0], v163[1], v248, v184[0], v184[1], v93[0], v93[1]);
						sta_u32_o(add64(v123, cat_w(add_r(v125, mul_r(splat(4u32 as u32), v185)), R([vdupq_n_u32(0); 2]))), v163, v93);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = fla((fp as u64).wrapping_add(45312), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				v195 = fla((fp as u64).wrapping_add(114176), 216);
				cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(114176), &v102, 216);
				v197 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 216);
				v198 = fla((fp as u64).wrapping_add(52224), 216);
				i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v102[0], v102[1], v105[0], v105[1], v105[2], v105[3]);
				cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(114176), &v102, 216);
				v202 = ld_u32(((fp as u64).wrapping_add(52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v197, v202);
				cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v102, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v102);
				v210 = clt_r(v93, mul_r(v203, v207));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(68352), 480);
					{ let c0: R<4> = splat64(v127 as u64); i54bf2d5bc35c72bc(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3], c0[0], c0[1], c0[2], c0[3]) };
					v216 = fla((fp as u64).wrapping_add(135680), 480);
					cpyb((fp as u64).wrapping_add(68352), (fp as u64).wrapping_add(135680), &v211, 480);
					v218 = fla((fp as u64).wrapping_add(59136), 288);
					{ let c0: R<4> = splat64(v127 as u64); ib15d0e72b80b15e4(cx, fp.wrapping_add(98304), v211[0], v211[1], v128[0], v128[1], v128[2], v128[3], v214[0], v214[1], v214[2], v214[3], c0[0], c0[1], c0[2], c0[3]) };
					v220 = fla((fp as u64).wrapping_add(126464), 288);
					cpyb((fp as u64).wrapping_add(59136), (fp as u64).wrapping_add(126464), &v211, 288);
					v222 = fla((fp as u64).wrapping_add(83712), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3]);
					cpyb((fp as u64).wrapping_add(83712), (fp as u64).wrapping_add(114176), &v211, 216);
					v225 = ld_u32(((fp as u64).wrapping_add(83712)) as *const u8, iota(0), 216);
					v226 = fla((fp as u64).wrapping_add(90624), 216);
					i335b8ffbb0f1ac2c(cx, fp.wrapping_add(98304), v211[0], v211[1], v105[0], v105[1], v105[2], v105[3]);
					cpyb((fp as u64).wrapping_add(90624), (fp as u64).wrapping_add(114176), &v211, 216);
					v230 = ld_u32(((fp as u64).wrapping_add(90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v231 = add_r(v225, v230);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v211, 64);
					v233 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v235 = lda_u32_o(add64(v233, splat64(4u64 as u64)), v211);
					v237 = { let c0: R<2> = mul_r(v231, v235); id4ea149b4728381e(cx, fp.wrapping_add(98304), v211[0], v211[1], v218[0], v218[1], v218[2], v218[3], c0[0], c0[1], v93[0], v93[1]) };
					sta_u32_o(add64(v143, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v237)), R([vdupq_n_u32(0); 2]))), v211, v93);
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

/// `order_passes_more`, called.
pub(super) unsafe extern "C" fn idb6a9c93d873b7fc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v38: bool;
	let mut v28: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: bool;
	'b3: {
		v1 = k;
		v11 = (fp as u64).wrapping_add(12032);
		iec955cecb6181907(cx, fp.wrapping_add(17408), v1[0], v1[1], a0, a1, a2);
		v13 = (fp as u64).wrapping_add(31744);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 144);
		v16 = (((v11.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v11.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = ifb64803d849ff25c(cx, fp.wrapping_add(17408), v1[0], v1[1], a0, v20);
		v23 = v21.wrapping_add(((v18 as u64)));
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((v24 >= v16)) {
			v38 = false;
			break 'b3;
		} else {
			v28 = 16u32.wrapping_mul(v24);
			(((v23 as u64)) as *mut u32).write_unaligned(v28);
			v32 = v21.wrapping_add(((v18.wrapping_add(4u32) as u64)));
			v33 = (((v32 as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(((v33 ^ 1u32)));
			v36 = (v28 < v16);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `k0_pass_clear_items_n`, called.
pub(super) unsafe extern "C" fn idb737ac1018ae124(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = ifb64803d849ff25c(cx, fp.wrapping_add(10752), v11[0], v11[1], a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `reach`, called.
pub(super) unsafe extern "C" fn idb7e7f4cebd769e7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `wv_claimant`, called.
pub(super) unsafe extern "C" fn idb84ad62ac59f8af(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9: u32, a10: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a8 = R([a8_0, a8_1]);
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	'b3: {
		v1 = k;
		v21 = a6.wrapping_add(324u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a8), splat(3u32 as u32))));
		v29 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v31 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v32 = v31;
		v33 = bic_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a4 as u64); i94c4ef189bab6493(cx, fp.wrapping_add(10752), v33[0], v33[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a6, a8[0], a8[1], a9) };
			v38 = bsl_r(v33, ceq_r(v36, splat(4294967295u32 as u32)), v31);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v31;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (((v21 as u64)) as *const u32).read_unaligned();
			v51 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v47 as u32), a8), splat(0u32 as u32))));
			v54 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v44, v51), 1);
			v55 = ibabb753c96cf243a(cx, fp.wrapping_add(10752), v44[0], v44[1], a1, v54[0], v54[1], a9);
			v56 = i8ded52abdc5c927b(cx, fp.wrapping_add(10752), v44[0], v44[1], a1, a4, a6, a8[0], a8[1], a9, a10);
			v57 = { let c0: R<4> = splat64(a1 as u64); let c1: R<4> = splat64(a2 as u64); let c2: R<4> = splat64(a4 as u64); let c3: R<4> = splat64(a5 as u64); let c4: R<4> = splat64(a6 as u64); let c5: R<4> = splat64(a7 as u64); ic294d86c587ebfb5(cx, fp.wrapping_add(10752), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], a3[0], a3[1], a3[2], a3[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], a8[0], a8[1], v55[0], v55[1], v56[0], v56[1], a9, a10) };
			v58 = cne_r(v57, splat(4294967295u32 as u32));
			v59 = v58;
			v60 = and_r(v44, v59);
			v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v57), splat(0u32 as u32))));
			v67 = ldg_u32_o(base_on(&v60, 0u64.wrapping_add((a7 as u64))), ix_on(v60, v64), 1);
			v71 = and_r(v58, ceq_r(v67, add_r(a8, splat(1u32 as u32))));
			v72 = bic_r(v44, v71);
			v74 = bsl_r(v44, bsl_r(v72, splat(4294967295u32 as u32), v57), splat(4294967295u32 as u32));
			v77 = v74;
			break 'b6;
		} else {
			v77 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v77;
}

/// `clif_t_ld`, called.
pub(super) unsafe extern "C" fn idb86b833c9d4c261(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<4>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 2]));
			v18 = { let c0: R<4> = add64(v15, cat_w(a2, R([vdupq_n_u32(0); 2]))); ia8b9202b32143c6c(cx, fp.wrapping_add(2048), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c0[2], c0[3], a3) };
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = id7b3e245c1b726b4(cx, fp.wrapping_add(0), v2[0], v2[1], v9, a1[0], a1[1], a2[0], a2[1], a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wv_run_walk`, called.
pub(super) unsafe extern "C" fn idb8bd331627fd1c7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: bool, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v3: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v207: u64;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v143: R<2>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v165: R<4>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	'b5: {
		v3 = k;
		v24 = (l64(a0)[first(&v3) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v3, v26);
		v28 = (l64(a5)[first(&v3) & 7] as u64);
		v30 = eq64(a5, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			v35 = add64(a0, splat64(200u64 as u64));
			v36 = fla((fp as u64).wrapping_add(13824), 56);
			cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v35), &v3, 56);
			v38 = fla((fp as u64).wrapping_add(13876), 56);
			v39 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
			v40 = ceq_r(v39, splat(2u32 as u32));
			v41 = v40;
			v42 = and_r(v3, v41);
			v43 = fla((fp as u64).wrapping_add(13868), 56);
			v44 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
			v46 = and_r(v40, ceq_r(v44, splat(1u32 as u32)));
			v47 = v46;
			v48 = and_r(v3, v47);
			v49 = fla((fp as u64).wrapping_add(13864), 56);
			v50 = ld_u32(((fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
			v53 = and_r(v46, cne_r(v50, splat(0u32 as u32)));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				v62 = fla((fp as u64).wrapping_add(10752), 4);
				v207 = (fp as u64).wrapping_add(10752);
				{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v55, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v64 = ib34193a72b0f9188(cx, fp.wrapping_add(13824), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v207);
				v66 = ceq_r(v64, splat(4294967295u32 as u32));
				v67 = and_r(v55, v66);
				v68 = orr_r(v54, v67);
				v69 = bic_r(v55, v68);
				v70 = any(&v69);
				if v70 {
					v74 = lda_u64(add64(a0, splat64(216u64 as u64)), v69);
					v75 = fla((fp as u64).wrapping_add(19456), 56);
					cpy(at((fp as u64).wrapping_add(19456), iota(0), 56), l64(v35), &v69, 56);
					v77 = ld_u64(((fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
					v78 = fla((fp as u64).wrapping_add(19488), 56);
					v79 = ld_u32(((fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
					v84 = lda_u32_o(add64(v77, mul64(cat_w(add_r(v79, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v69);
					v85 = i7dded5eff5cf47b4(cx, fp.wrapping_add(22016), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v84[0], v84[1]);
					v87 = lda_u32(add64(v85, splat64(344u64 as u64)), v69);
					v88 = sub_r(v87, splat(1u32 as u32));
					v89 = i0946998f55ddd083(cx, fp.wrapping_add(13824), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3]);
					v92 = lda_u32_o(add64(v74, cat_w(v64, R([vdupq_n_u32(0); 2]))), v69);
					(v95, v96, v97, v98, v99) = (v69, v92, v68, a7, a7);
					'l8: loop {
						'b13: {
							v100 = any(&v95);
							if v100 {
								v109 = cne_r(v96, splat(0u32 as u32));
								v110 = and_r(v95, v109);
								v111 = any(&v110);
								if v111 {
									'b18: {
										v114 = sub_r(v96, splat(1u32 as u32));
										v115 = id66b034f62582113(cx, fp.wrapping_add(13824), v110[0], v110[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v85[0], v85[1], v85[2], v85[3], v114[0], v114[1]);
										v116 = v115;
										v117 = and_r(v110, v116);
										v118 = any(&v117);
										if v118 {
											v122 = ne64(v89, splat64(0u64 as u64));
											v123 = and_r(v117, v122);
											v124 = any(&v123);
											if v124 {
												{ let a = l64(add64(v89, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v123); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
												break 'b18;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									}
									'b23: {
										v128 = lda_u64(add64(v85, splat64(600u64 as u64)), v110);
										v129 = mul_r(splat(4u32 as u32), v114);
										v134 = lda_u32(add64(v85, add64(v128, cat_w(v129, R([vdupq_n_u32(0); 2])))), v110);
										v136 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v134.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v137 = and_r(v110, v136);
										v138 = bic_r(v110, v137);
										v139 = bic_r(v138, v97);
										v140 = any(&v139);
										if v140 {
											'b24: {
												cpy(at((fp as u64).wrapping_add(13824), iota(0), 56), l64(v35), &v139, 56);
												v147 = ld_u32(((fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
												v148 = ceq_r(v147, splat(4u32 as u32));
												v149 = v148;
												v150 = and_r(v139, v149);
												v151 = ld_u32(((fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
												v153 = and_r(v148, ceq_r(v151, splat(1u32 as u32)));
												v154 = v153;
												v155 = and_r(v139, v154);
												v156 = any(&v155);
												if v156 {
													v165 = i6df3337434839141(cx, fp.wrapping_add(13824), v155[0], v155[1], v85[0], v85[1], v85[2], v85[3], v114[0], v114[1], v88[0], v88[1]);
													v167 = lda_u32(add64(a0, splat64(248u64 as u64)), v155);
													v170 = bsl_r(v155, lt64s(cat_w(v167, R([vdupq_n_u32(0); 2])), v165), v153);
													v173 = v170;
													break 'b24;
												} else {
													v173 = v153;
													break 'b24;
												}
											}
											v174 = v173;
											v175 = and_r(v139, v174);
											v176 = orr_r(v137, v175);
											v177 = bic_r(v139, v176);
											v178 = bic_r(v177, v97);
											v179 = any(&v178);
											if v179 {
												v181 = ia22ca30b16df11f5(cx, fp.wrapping_add(13824), v178[0], v178[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v85[0], v85[1], v85[2], v85[3], v114[0], v114[1]);
												v183 = ceq_r(v181, R([vdupq_n_u32(0); 2]));
												v184 = and_r(v178, v183);
												v185 = orr_r(v176, v184);
												v186 = bic_r(v178, v185);
												v187 = bic_r(v186, v97);
												v188 = any(&v187);
												if v188 {
													v192 = { let c0: R<2> = orr_r(v114, splat(2147483648u32 as u32)); let c1: R<2> = splat((1i64 as i32) as u32); i71f2f70b97ee68e9(cx, fp.wrapping_add(13824), v187[0], v187[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], c1[0], c1[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], v98[0], v98[1]) };
													v193 = bsl_r(v187, v192, v98);
													if a4 {
														v196 = bsl_r(v187, v192, v99);
														v197 = orr_r(v97, v187);
														(v159, v160, v161) = (v197, v193, v196);
														break 'b23;
													} else {
														(v159, v160, v161) = (v97, v193, v99);
														break 'b23;
													}
												} else {
													(v159, v160, v161) = (v97, v98, v99);
													break 'b23;
												}
											} else {
												(v159, v160, v161) = (v97, v98, v99);
												break 'b23;
											}
										} else {
											(v159, v160, v161) = (v97, v98, v99);
											break 'b23;
										}
									}
									v162 = bic_r(v110, v159);
									v163 = any(&v162);
									if v163 {
										v200 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
										v204 = lda_u32(add64(v74, cat_w(add_r(v200, v129), R([vdupq_n_u32(0); 2]))), v162);
										(v95, v96, v97, v98, v99) = (v162, v204, v159, v160, v161);
										continue 'l8;
									} else {
										(v102, v103, v104) = (v159, v160, v161);
										break 'b13;
									}
								} else {
									(v102, v103, v104) = (v97, v98, v99);
									break 'b13;
								}
							} else {
								(v102, v103, v104) = (v97, v98, v99);
								break 'b13;
							}
						}
						v105 = bic_r(v69, v102);
						v106 = bsl_r(v105, v103, v104);
						v60 = v106;
						break 'b5;
					}
				} else {
					v60 = a7;
					break 'b5;
				}
			} else {
				v60 = a7;
				break 'b5;
			}
		} else {
			v58 = i5f5d42e416b0afcd(cx, fp.wrapping_add(0), v3[0], v3[1], v24, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a4, v28, a6[0], a6[1], a7[0], a7[1]);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `rel_end`, called.
#[inline]
pub(super) unsafe extern "C" fn idba2a47d9283e500(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `ch_term`, called.
pub(super) unsafe extern "C" fn idbaabe316f894474(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b3: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v22 = (words2(v21)[first(&v1) & 7] as u32);
		v23 = i530c691aab33b3dc(cx, fp.wrapping_add(8704), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v22, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u32(v20, v26);
			v30 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(8704), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], v29[0], v29[1], v23[0], v23[1], c0[0], c0[1]) };
			sta_u64(a3, v26, v30);
			(v34, v35) = (v26, 1u32);
			break 'b3;
		} else {
			(v34, v35) = (v8, v11);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = add64(a0, splat64(192u64 as u64));
				v40 = lda_u32(v39, v36);
				v41 = (words2(v40)[first(&v36) & 7] as u32);
				v42 = i530c691aab33b3dc(cx, fp.wrapping_add(8704), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], v41, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
				v44 = cne_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v36, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(v39, v45);
					v52 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(8704), v45[0], v45[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], v42[0], v42[1], c0[0], c0[1]) };
					sta_u64(a3, v45, v52);
					v54 = bsl_r(v45, splat(4u32 as u32), splat(v35 as u32));
					v55 = orr_r(v34, v45);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v60 = bic_r(v36, v58);
			v61 = any(&v60);
			if v61 {
				'b14: {
					v63 = add64(a0, splat64(196u64 as u64));
					v64 = lda_u32(v63, v60);
					v65 = (words2(v64)[first(&v60) & 7] as u32);
					v66 = i530c691aab33b3dc(cx, fp.wrapping_add(8704), v60[0], v60[1], a0[0], a0[1], a0[2], a0[3], v65, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
					v68 = cne_r(v66, splat(4294967295u32 as u32));
					v69 = and_r(v60, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u32(v63, v69);
						v74 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(8704), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v73[0], v73[1], v66[0], v66[1], c0[0], c0[1]) };
						sta_u64(a3, v69, v74);
						v76 = bsl_r(v69, splat(5u32 as u32), v59);
						v77 = orr_r(v58, v69);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v58, v59);
						break 'b14;
					}
				}
				v82 = bic_r(v60, v80);
				v83 = any(&v82);
				if v83 {
					v86 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v87 = (words2(v86)[first(&v82) & 7] as u32);
					v88 = i530c691aab33b3dc(cx, fp.wrapping_add(8704), v82[0], v82[1], a0[0], a0[1], a0[2], a0[3], v87, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
					v90 = cne_r(v88, splat(4294967295u32 as u32));
					v91 = and_r(v82, v90);
					v92 = bsl_r(v91, splat(6u32 as u32), v81);
					v93 = orr_r(v80, v91);
					v94 = bic_r(v82, v93);
					v95 = bsl_r(v94, splat(0u32 as u32), v92);
					v49 = v95;
					break 'b8;
				} else {
					v49 = v81;
					break 'b8;
				}
			} else {
				v49 = v59;
				break 'b8;
			}
		} else {
			v49 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `consolidate_encsum_items_inner`, called.
pub(super) unsafe extern "C" fn idbe67db956da0dd2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = ic664e2de18f96e99(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `layer_part_rows`, called.
pub(super) unsafe extern "C" fn idc241e3be36f8107(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	v1 = k;
	v13 = fla((fp as u64).wrapping_add(2816), 4);
	zrow((fp as u64).wrapping_add(2816), &v1, 8);
	v15 = add64(a0, splat64(44u64 as u64));
	v16 = lda_u32(v15, v1);
	{ let v = v16; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v18 = fla((fp as u64).wrapping_add(2944), 4);
	v20 = lda_u32(add64(a0, splat64(48u64 as u64)), v1);
	{ let v = v20; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v23 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v24 = ceq_r(v23, splat(4294967295u32 as u32));
	v25 = v24;
	v26 = bic_r(v1, v25);
	v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v26), R([vdupq_n_u32(0); 2]));
	v30 = orr_r(v24, v28);
	v31 = and_r(v1, v30);
	v32 = fla((fp as u64).wrapping_add(3584), 4);
	cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v31, 8);
	v34 = bic_r(v1, v31);
	v35 = any(&v34);
	if v35 {
		'b5: {
			v37 = i3ff64614079781c7(cx, fp.wrapping_add(4096), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3]);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v34, v39);
			v41 = any(&v40);
			if v41 {
				v44 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r))));
				{ let v = v44; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v40, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v40, 8);
				v47 = orr_r(v31, v40);
				v50 = v47;
				break 'b5;
			} else {
				v50 = v31;
				break 'b5;
			}
		}
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u32(v15, v51);
			v55 = add64(a0, splat64(8u64 as u64));
			v56 = lda_u64(v55, v51);
			v57 = { let c0: R<2> = splat(4u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(5632), v51[0], v51[1], v56[0], v56[1], v56[2], v56[3], 0u32, v37[0], v37[1], c0[0], c0[1], 0u64) };
			{ let v = add_r(v54, (lo::<2, 4>(v57))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v51, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v62 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r))));
			v63 = lda_u64(v55, v51);
			v64 = { let c0: R<2> = splat(2u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(5632), v51[0], v51[1], v63[0], v63[1], v63[2], v63[3], 0u32, v37[0], v37[1], c0[0], c0[1], 0u64) };
			{ let v = add_r(v62, (lo::<2, 4>(v64))); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v51, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v51, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f16_start`, called.
#[inline]
pub(super) unsafe extern "C" fn idc4a38fc285d4485(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i3f8f3dc75befe5dc(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `wave_gate_pick`'s chunk of every lane.
pub(super) unsafe fn idc4b5f277a2cb805(cx: Cx) {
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
	ibb3c37d9e9b2f199(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

