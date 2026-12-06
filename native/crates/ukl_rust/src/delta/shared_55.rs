//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_item`, called.
pub(super) unsafe fn if6c88717e29125e0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<4>, a5: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v97: R<4>;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: u32;
	let mut v77: R<4>;
	let mut v79: u32;
	let mut v82: R<4>;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v92: R<2>;
	let mut v95: R<2>;
	v8 = k;
	v97 = fla((cx.fp as u64).wrapping_add(0), 4);
	v98 = (cx.fp as u64).wrapping_add(0);
	v99 = a5.wrapping_sub(v98);
	v100 = add64(v97, splat64(v99 as u64));
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = mul_r(splat(2u32 as u32), a3);
	v50 = add_r(splat(v46 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(0u32 as u32))));
	v53 = ldg_u32_o((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v50), 1);
	{ let v = v53; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v99 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v99 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v55 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v99 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
	v56 = fla((cx.fp as u64).wrapping_add(7936), 168);
	ib578f8147cb48504(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = fla((cx.fp as u64).wrapping_add(25600), 168);
	cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(25600), &v8, 168);
	cpy(l64(a4), at((cx.fp as u64).wrapping_add(7936), iota(0), 168), &v8, 168);
	v61 = add64(a4, splat64(168u64 as u64));
	v62 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v99 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
	v66 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v62), splat(0u32 as u32))));
	v69 = ldg_u64_o((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v8, v66), 1);
	sta_u64(v61, v8, v69);
	v72 = add64(a4, splat64(176u64 as u64));
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v72, v8, splat64(((v74 as i64)) as u64));
	v77 = add64(a4, splat64(184u64 as u64));
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v77, v8, splat64(((v79 as i64)) as u64));
	v82 = add64(a4, splat64(192u64 as u64));
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	sta_u64(v82, v8, splat64(((v84 as i64)) as u64));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v92 = add_r(splat(v89 as u32), mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32))));
	v95 = ldg_u32_o((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v8, v92), 1);
	return v95;
}

/// `merge_count_items_n`, called.
pub(super) unsafe fn if7025154825fb382(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u64;
	v1 = k;
	v8 = (cx.fp as u64).wrapping_add(14080);
	i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v10 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	v13 = (((v8.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(4u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
	v17 = (cx.fp as u64).wrapping_add(22784);
	i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v13);
	v19 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
	v22 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v23 = (((v14 as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	return v22;
}

/// `ch_arity`, called.
pub(super) unsafe fn if72ec7c8d53ac8a8(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i078acdc776425a98(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i500331883cf954c0(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i525730ff09ace638(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, splat64(a0 as u64), splat(v14 as u32), v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							i20e84aa10109a482(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, splat64(a0 as u64), v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i525730ff09ace638(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, splat64(a0 as u64), splat(v14 as u32), v29);
								i20e84aa10109a482(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, splat64(a0 as u64), v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i500331883cf954c0(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							(v28, v29, v30, v31, v32) = (v37, v70, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn if72f8b37343028be(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i9a28ae0467230448(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_f17_group`, called.
pub(super) unsafe fn if780d15932b1a1ba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `ungiven_one`, called.
pub(super) unsafe fn if788aad76469fea1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v16: i32;
	let mut v17: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v29: u32;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v45: u64;
	let mut v51: i32;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v93: R<2>;
	let mut v80: u32;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v106: u32;
	let mut v108: u64;
	let mut v113: u64;
	let mut v114: i32;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v123: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v17 = 0i64;
		v19 = i0b6c2ba0634ec9f8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v29 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v27 < v29)) {
					v37 = v27;
					break 'b6;
				} else {
					v37 = v29;
					break 'b6;
				}
			}
			'b11: {
				if v24 {
					if ((0u32 < v37)) {
						(v39, v40, v41, v42, v43) = (v23, 0u32, splat(v16 as u32), splat(0u32 as u32), v22);
						'l12: loop {
							'b19: {
								v45 = (((base_on(&v39, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v51 = (((base_on(&v39, (a3.wrapping_add(((v45.wrapping_add(((4u32.wrapping_mul(v40) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v52 = bsl_r(v39, splat(v51 as u32), v41);
								v53 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v52.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v54 = v53;
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									v68 = i4c282e3f16f62e69(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v55, a0, a1, a2, a3, v40, a4);
									v69 = bsl_r(v55, v68, v53);
									v72 = v69;
									break 'b19;
								} else {
									v72 = v53;
									break 'b19;
								}
							}
							v73 = v72;
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(0u32 as u32), v42);
							v76 = orr_r(v43, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v40.wrapping_add(1u32);
								if v78 {
									if ((v80 < v37)) {
										(v39, v40, v41, v42, v43) = (v77, v80, v52, v75, v76);
										continue 'l12;
									} else {
										(v58, v59) = (v76, v75);
										break 'b11;
									}
								} else {
									(v58, v59) = (v76, v75);
									break 'b11;
								}
							} else {
								(v58, v59) = (v76, v75);
								break 'b11;
							}
						}
					} else {
						(v58, v59) = (v22, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v58, v59) = (v22, splat(0u32 as u32));
					break 'b11;
				}
			}
			v60 = bic_r(v23, v58);
			v61 = any(&v60);
			if v61 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v61 {
								if ((0u32 < a4)) {
									(v95, v96) = (0u32, splat64(v17 as u64));
									'l30: loop {
										v97 = i997796c9cc004588(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, a0, a1, a2);
										v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
										i2a20df105a2db0ef(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, a0, v97);
										v100 = fla((cx.fp as u64).wrapping_add(26624), 80);
										cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v60, 80);
										v102 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v60, v98, a2, splat(v95 as u32));
										v103 = bsl_w(v60, v102, v96);
										i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v60, a5, a6, v95, v103);
										if v61 {
											v123 = v95.wrapping_add(1u32);
											if v61 {
												if ((v123 < a4)) {
													(v95, v96) = (v123, v103);
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v106 = ((-1i64 as i32) as u32);
						v108 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v113 = a5.wrapping_add(((v108.wrapping_add(((4u32.wrapping_mul(a6) as u64))) as u64)));
						v114 = (v106 as i32);
						(((v113 as u64)) as *mut i32).write_unaligned(v114);
						i73fa5eca896f3e7e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v60, a5, a6, v114);
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v93 = bsl_r(v60, splat(1u32 as u32), v59);
				v33 = v93;
				break 'b5;
			} else {
				v33 = v59;
				break 'b5;
			}
		} else {
			v33 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v33;
}

/// `cache_is_key`, called.
pub(super) unsafe fn if7a74998b6fd1330(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<2>;
	let mut v10: bool;
	let mut v11: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v35: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = false;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v11);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v35, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v35, v34);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v59, v58);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v11, v10);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `enc_join`, called.
pub(super) unsafe fn if7b23fe14eeaec56(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v10: i64;
	let mut v17: u32;
	let mut v37: R<4>;
	let mut v38: i64;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: R<4>;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v140: R<4>;
	let mut v145: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v180: R<4>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v199: R<4>;
	let mut v203: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v206: u32;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v228: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	v4 = k;
	v10 = 0i64;
	v17 = 0u32;
	v37 = lda_u64_o(add64(a0, splat64(240u64 as u64)), v4);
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
					v113 = lda_u64(add64(v37, cat_w(v101, R([vdupq_n_u32(0); 2]))), v92);
					v117 = lda_u64(add64(v37, cat_w(add_r(v101, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					v118 = fla((cx.fp as u64).wrapping_add(18176), 16);
					v122 = lda_u64(add64(v37, cat_w(add_r(v101, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					stj_u64(v92, v122, |j| (((cx.fp as u64).wrapping_add(18176)).wrapping_add(j as u64 * 16)) as *mut u8);
					v124 = fla((cx.fp as u64).wrapping_add(18184), 16);
					v128 = lda_u64(add64(v37, cat_w(add_r(v101, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					stj_u64(v92, v128, |j| (((cx.fp as u64).wrapping_add(18184)).wrapping_add(j as u64 * 16)) as *mut u8);
					v130 = fla((cx.fp as u64).wrapping_add(18688), 16);
					v134 = lda_u64(add64(v37, cat_w(add_r(v101, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					stj_u64(v92, v134, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(j as u64 * 16)) as *mut u8);
					v136 = fla((cx.fp as u64).wrapping_add(18696), 16);
					v140 = lda_u64(add64(v37, cat_w(add_r(v101, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					stj_u64(v92, v140, |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(j as u64 * 16)) as *mut u8);
					v145 = lda_u32(add64(v37, cat_w(add_r(v101, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					sta_u64(add64(v37, cat_w(add_r(v101, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v92, v63);
					sta_u32(add64(v37, cat_w(add_r(v101, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v92, v64);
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
					i6d3503e18808ea94(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v92, v40, v118);
					v177 = fla((cx.fp as u64).wrapping_add(22528), 16);
					cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(22528), &v92, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19456), iota(0), 16), &v92, 16);
					v180 = fla((cx.fp as u64).wrapping_add(19968), 16);
					i7c4f232aaf4ba584(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v92, v50, v130);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(22528), &v92, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19968), iota(0), 16), &v92, 16);
					v186 = bsl_r(v92, add_r(v64, and_r(v145, splat(65535u32 as u32))), v64);
					v187 = cat_w(v110, R([vdupq_n_u32(0); 2]));
					v188 = v117;
					v190 = sub64(v188, v113);
					v191 = { let w0 = l64(v190); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v193 = bsl_r(v92, (lo::<2, 4>(v191)), v71);
					v195 = bsl_r(v92, sub_r(splat(64u32 as u32), v193), v72);
					v199 = bsl_w(v92, add64(v63, mul64(v187, cat_w(v195, R([vdupq_n_u32(0); 2])))), v63);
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
				v209 = i1a5e494a3a003466(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v85, a0, a1, 0u32);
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
				v222 = i6096134118df0c8c(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v217, a0, a1, sub_r(v220, splat(1u32 as u32)));
				v223 = lda_u32(v56, v217);
				v224 = i25849a5edc5f2b78(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v217, v213, v222, v223);
				v225 = bsl_w(v217, v224, splat64((0i64 as i64) as u64));
				v228 = v225;
				break 'b14;
			} else {
				v228 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		sta_u64_o(add64(v37, cat_w(a2, R([vdupq_n_u32(0); 2]))), v4, v76);
		sta_u64_o(add64(v37, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v77);
		v238 = add64(v37, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v239 = fla((cx.fp as u64).wrapping_add(12840), 88);
		v240 = ld_u64(((cx.fp as u64).wrapping_add(12840)) as *const u8, iota(0), 88);
		sta_u64_o(v238, v4, v240);
		v244 = add64(v37, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v245 = fla((cx.fp as u64).wrapping_add(12848), 88);
		v246 = ld_u64(((cx.fp as u64).wrapping_add(12848)) as *const u8, iota(0), 88);
		sta_u64_o(v244, v4, v246);
		v250 = add64(v37, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v251 = fla((cx.fp as u64).wrapping_add(12856), 88);
		v252 = ld_u64(((cx.fp as u64).wrapping_add(12856)) as *const u8, iota(0), 88);
		sta_u64_o(v250, v4, v252);
		v256 = add64(v37, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v257 = fla((cx.fp as u64).wrapping_add(12864), 88);
		v258 = ld_u64(((cx.fp as u64).wrapping_add(12864)) as *const u8, iota(0), 88);
		sta_u64_o(v256, v4, v258);
		sta_u64_o(add64(v37, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v78);
		sta_u32_o(add64(v37, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v79);
		sta_u32_o(add64(v37, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v57);
		sta_u64_o(add64(v37, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v80);
		sta_u64_o(add64(v37, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v213);
		sta_u64_o(add64(v37, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2]))), v4, v228);
		v286 = add64(v37, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v287 = v81;
		v288 = bic_r(v4, v287);
		sta_u32_o(v286, v4, bsl_r(v288, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `wv_doc`, called.
pub(super) unsafe fn if7c457fda8d702db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a2);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	stj_u64(v0, splat64(v22.wrapping_add(((v28 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(j as u64 * 168)) as *mut u8);
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	stj_u64(v0, splat64(v36.wrapping_add(((v42 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(j as u64 * 168)) as *mut u8);
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	stj_u64(v0, splat64(v56 as u64), |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(j as u64 * 168)) as *mut u8);
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(j as u64 * 168)) as *mut u8);
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i0ba56d3dad366b63(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, splat64(v48 as u64), add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

/// `layer_kills_n`, called.
pub(super) unsafe fn if804fffb506e0af0(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	'b3: {
		v1 = k;
		v7 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v8 = v7;
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(16u64 as u64));
			v13 = lda_u64(v12, v9);
			v14 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, v13);
			v15 = lda_u64(v12, v9);
			v17 = lda_u32_o(add64(v15, splat64(8u64 as u64)), v9);
			v19 = bsl_r(v9, sub_r(v14, v17), splat(0u32 as u32));
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v22;
}

/// `wave_retract_clear_items_n`, called.
pub(super) unsafe fn if8131b52555c6f5e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `cache_is_key`, called.
pub(super) unsafe fn if82111788f2fa92b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v41: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v70: u32;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ldg_u32_o(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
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
							v51 = lda_u32(add64(a4, splat64((((v37 as u64)).wrapping_mul(4u64)) as u64)), v36);
							v53 = cne_r(v47, v51);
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

/// `ukl_tg_min`, called.
pub(super) unsafe fn if8bf43d88d7e9f5e(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v24: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v40: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v41: u32;
	let mut v64: R<2>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v11 = and_r(a1, splat(7));
		v12 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v13 = a2.checked_div(8u32).unwrap_or(0);
		if ((v13 <= 1u32)) {
			v16 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v24 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v20 = ceq_r(v11, splat(0u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v12, 4, v21, splat(v18 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v34, v35, v36, v37) = (v0, v11, splat(4294967295u32 as u32), splat(v6 as u32));
			'l7: loop {
				'b12: {
					v38 = any(&v34);
					if v38 {
						v45 = clt_r(v35, splat(v13 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							v52 = add64(splat64(a3 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v53 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v46, v35), 4);
							v55 = clt_r(v53, v36);
							v56 = and_r(v46, v55);
							v57 = bic_r(v46, v55);
							v58 = ld_u32(base_on(&v56, 0u64.wrapping_add((a3 as u64))), ix_on(v56, v35), 4);
							v60 = bsl_r(v57, v36, bsl_r(v56, v58, v37));
							v61 = bsl_r(v46, v60, v36);
							if v47 {
								v64 = add_r(v35, splat(8u32 as u32));
								(v34, v35, v36, v37) = (v46, v64, v61, v60);
								continue 'l7;
							} else {
								v40 = v61;
								break 'b12;
							}
						} else {
							v40 = v36;
							break 'b12;
						}
					} else {
						v40 = v36;
						break 'b12;
					}
				}
				v41 = { let v = words2(v40); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v24 = v41;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `semi_row`, called.
pub(super) unsafe fn if8c293640762800e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool, a3: R<2>, a4: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v185: R<4>;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v6: R<2>;
	let mut v15: i32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v51: i32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v91: R<2>;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v105: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v134: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	'b5: {
		v0 = k;
		v185 = fla((cx.fp as u64).wrapping_add(0), 4);
		v186 = (cx.fp as u64).wrapping_add(0);
		v187 = a4.wrapping_sub(v186);
		v188 = add64(v185, splat64(v187 as u64));
		v6 = R([vdupq_n_u32(0); 2]);
		v15 = 0i32;
		v18 = (cx.fp as u64).wrapping_add(6656);
		v19 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v21 as u32)));
		v24 = (cx.fp as u64).wrapping_add(9988);
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
		v29 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v19 as u64) as *const u8, (v29 as u64) as *mut u8, 8);
		v31 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v29 as u64) as *const u8, (v31 as u64) as *mut u8, 8);
		core::ptr::copy((v31 as u64) as *const u8, (v18 as u64) as *mut u8, 8);
		v34 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v37 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v41 as u32)));
		core::ptr::copy((v19 as u64) as *const u8, (v29 as u64) as *mut u8, 8);
		v45 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v29 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		core::ptr::copy((v45 as u64) as *const u8, (v34 as u64) as *mut u8, 8);
		v49 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v49 != 0u32)) as i32);
		v52 = (((v18 as u64)) as *const u32).read_unaligned();
		v53 = i0b6c2ba0634ec9f8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v52, a3);
		v54 = (cx.fp as u64).wrapping_add(6660);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v56 = i0b6c2ba0634ec9f8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v55, a3);
		v59 = and_r(v53, ceq_r(v56, R([vdupq_n_u32(0); 2])));
		v60 = and_r(v0, v59);
		v61 = any(&v60);
		if v61 {
			'b6: {
				v63 = (((v18 as u64)) as *const u32).read_unaligned();
				{ let v = splat(v63 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v60, v, o); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v65 = (!a2);
				if v65 {
					v91 = splat(if v65 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v74 = (((v34 as u64)) as *const u32).read_unaligned();
					v76 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v77 = (((v18 as u64)) as *const u32).read_unaligned();
					v79 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v80 = i997796c9cc004588(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, a0, v77, a3);
					v81 = fla((cx.fp as u64).wrapping_add(16128), 80);
					i2a20df105a2db0ef(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, a0, v80);
					v83 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v60, 80);
					v85 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, v81, a3, splat(v79 as u32));
					v86 = i2f6634d0670bc753(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v60, a0, v74, v76, v85);
					v89 = bsl_r(v60, cne_r(and_r(v86, splat(1)), splat(v51 as u32)), splat(if v65 { u32::MAX } else { 0 }));
					v91 = v89;
					break 'b6;
				}
			}
			v92 = v91;
			v93 = bic_r(v60, v92);
			v94 = bsl_r(v93, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v68, v69) = (v60, v94);
			break 'b5;
		} else {
			(v68, v69) = (v6, splat(v15 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = bic_r(v0, v68);
		v71 = any(&v70);
		if v71 {
			'b14: {
				v96 = ceq_r(v53, R([vdupq_n_u32(0); 2]));
				v98 = and_r(v56, v96);
				v99 = and_r(v70, v98);
				v100 = any(&v99);
				if v100 {
					'b15: {
						v105 = (((v54 as u64)) as *const u32).read_unaligned();
						{ let v = splat(v105 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v99, v, o); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v107 = (!a2);
						if v107 {
							v134 = splat(if v107 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v116 = (cx.fp as u64).wrapping_add(7172);
							v117 = (((v116 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v120 = (((v54 as u64)) as *const u32).read_unaligned();
							v122 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v123 = i997796c9cc004588(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, a0, v120, a3);
							v124 = fla((cx.fp as u64).wrapping_add(16128), 80);
							i2a20df105a2db0ef(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, a0, v123);
							v126 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v99, 80);
							v128 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, v124, a3, splat(v122 as u32));
							v129 = i2f6634d0670bc753(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v99, a0, v117, v119, v128);
							v132 = bsl_r(v99, cne_r(and_r(v129, splat(1)), splat(v51 as u32)), splat(if v107 { u32::MAX } else { 0 }));
							v134 = v132;
							break 'b15;
						}
					}
					v135 = v134;
					v136 = bic_r(v99, v135);
					v138 = bsl_r(v99, bsl_r(v136, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v69);
					v139 = orr_r(v68, v99);
					(v110, v111) = (v139, v138);
					break 'b14;
				} else {
					(v110, v111) = (v68, v69);
					break 'b14;
				}
			}
			v112 = bic_r(v70, v110);
			v113 = any(&v112);
			if v113 {
				v143 = orr_r(v96, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v144 = and_r(v112, v143);
				v145 = bsl_r(v144, splat((0i64 as i32) as u32), v111);
				v146 = orr_r(v110, v144);
				v147 = bic_r(v112, v146);
				v148 = any(&v147);
				if v148 {
					v151 = (((v54 as u64)) as *const u32).read_unaligned();
					{ let v = splat(v151 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v147, v, o); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v187 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v153 = (((v54 as u64)) as *const u32).read_unaligned();
					v155 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v156 = i997796c9cc004588(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, a0, v153, a3);
					v157 = fla((cx.fp as u64).wrapping_add(16128), 80);
					i2a20df105a2db0ef(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, a0, v156);
					v159 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v147, 80);
					v161 = iff6b96e2c607b59e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, v157, a3, splat(v155 as u32));
					v162 = (((v34 as u64)) as *const u32).read_unaligned();
					v163 = a1.wrapping_add(44u64);
					v164 = (((v163 as u64)) as *const u32).read_unaligned();
					v165 = i2f6634d0670bc753(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v147, a0, v162, v164, v161);
					v166 = (cx.fp as u64).wrapping_add(7172);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = (((v163 as u64)) as *const u32).read_unaligned();
					v169 = i2f6634d0670bc753(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v147, a0, v167, v168, v161);
					v170 = and_r(v169, splat(1));
					v173 = ceq_r(v170, and_r(v165, splat(1)));
					v174 = and_r(v147, v173);
					v175 = bsl_r(v174, splat((0i64 as i32) as u32), v145);
					v176 = orr_r(v146, v174);
					v177 = bic_r(v147, v176);
					v179 = cne_r(v170, splat(v51 as u32));
					v180 = bic_r(v177, v179);
					v182 = bsl_r(v177, bsl_r(v180, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v175);
					v103 = v182;
					break 'b11;
				} else {
					v103 = v145;
					break 'b11;
				}
			} else {
				v103 = v111;
				break 'b11;
			}
		} else {
			v103 = v69;
			break 'b11;
		}
	}
	return v103;
}

/// `runs_get`, called.
pub(super) unsafe fn if8eb62291077406f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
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

/// `clif_f16_start`, called.
#[inline]
pub(super) unsafe fn if9135846a1782742(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i930ff78e33c7a8f1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `wv_map_entry`, called.
pub(super) unsafe fn if979b25c0aea7994(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v32: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v87: u32;
	'b3: {
		v1 = k;
		v9 = 0u32;
		v11 = R([vdupq_n_u32(0); 2]);
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a2.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v19.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v23 == 0u32)) {
			v32 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b7: {
				v27 = v23.wrapping_sub(1u32);
				v28 = i4a3c20478ad36ed3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a3, a4, a5);
				v29 = and_r(v28, splat(v27 as u32));
				if ((0u32 <= v27)) {
					(v34, v35, v36, v37, v38) = (v1, v29, splat(v9 as u32), v11, 0u32);
					'l6: loop {
						'b12: {
							v40 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35));
							v43 = ld_u32(base_on(&v34, 0u64.wrapping_add((v21 as u64))), ix_on(v34, v40), 1);
							v45 = ceq_r(v43, splat(0u32 as u32));
							v46 = and_r(v34, v45);
							v47 = bsl_r(v46, splat(0u32 as u32), v36);
							v48 = orr_r(v37, v46);
							v49 = bic_r(v34, v48);
							v50 = any(&v49);
							if v50 {
								'b13: {
									v61 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
									v62 = v61;
									v63 = and_r(v49, v62);
									v64 = any(&v63);
									if v64 {
										v73 = ia306ad53090902ab(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v63, a0, a1, a2, a3, v43, a4, a5);
										v74 = bsl_r(v63, v73, v61);
										v77 = v74;
										break 'b13;
									} else {
										v77 = v61;
										break 'b13;
									}
								}
								v78 = v77;
								v79 = and_r(v49, v78);
								v80 = bsl_r(v79, v43, v47);
								v81 = orr_r(v48, v79);
								v82 = bic_r(v49, v81);
								v85 = bsl_r(v82, and_r(add_r(v35, splat(1u32 as u32)), splat(v27 as u32)), v35);
								(v67, v68, v69) = (v81, v85, v80);
								break 'b12;
							} else {
								(v67, v68, v69) = (v48, v35, v47);
								break 'b12;
							}
						}
						v70 = bic_r(v34, v67);
						v71 = any(&v70);
						if v71 {
							v87 = v38.wrapping_add(1u32);
							if v71 {
								if ((v87 <= v27)) {
									(v34, v35, v36, v37, v38) = (v70, v68, v69, v67, v87);
									continue 'l6;
								} else {
									(v52, v53) = (v67, v69);
									break 'b7;
								}
							} else {
								(v52, v53) = (v67, v69);
								break 'b7;
							}
						} else {
							(v52, v53) = (v67, v69);
							break 'b7;
						}
					}
				} else {
					(v52, v53) = (v11, splat(v9 as u32));
					break 'b7;
				}
			}
			v54 = bic_r(v1, v52);
			v55 = bsl_r(v54, splat(0u32 as u32), v53);
			v32 = v55;
			break 'b3;
		}
	}
	return v32;
}

/// `sk_add_shared`, called.
pub(super) unsafe fn if984a34c65454039(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v118: R<4>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<4>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<4>;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	v11 = k;
	v27 = a1;
	v28 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<2, 4>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i18811cdb2b695760(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<2, 4>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words2(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<2, 4>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `src_diff`, called.
pub(super) unsafe fn if9ce57041abcb798(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: i32;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v81: u64;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v63: R<2>;
	let mut v79: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0i32;
		v13 = add64(a0, splat64(176u64 as u64));
		v14 = lda_u64(v13, v1);
		v16 = ne64(v14, splat64(0u64 as u64));
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(v13, v17);
			v22 = lda_u64_o(add64(v20, splat64(600u64 as u64)), v17);
			v28 = lda_u32_o(add64(v20, add64(v22, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v17);
			(v31, v32) = (v17, v28);
			break 'b3;
		} else {
			(v31, v32) = (v5, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v1, v31);
		v34 = any(&v33);
		if v34 {
			'b11: {
				v36 = fla((cx.fp as u64).wrapping_add(6912), 4);
				v81 = (cx.fp as u64).wrapping_add(6912);
				v37 = fla((cx.fp as u64).wrapping_add(7168), 1);
				v38 = fla((cx.fp as u64).wrapping_add(9984), 80);
				i623baaf2f4a2ea62(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, a1, v81, v37);
				v40 = fla((cx.fp as u64).wrapping_add(29184), 80);
				cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(29184), &v33, 80);
				v43 = ld_u64(((cx.fp as u64).wrapping_add(9984).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v45 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v47 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9984).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v48 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v49 = v48;
				v50 = bic_r(v33, v49);
				v51 = any(&v50);
				if v51 {
					'b12: {
						v56 = v47;
						v57 = and_r(v50, v56);
						v58 = bic_r(v50, v56);
						v59 = any(&v57);
						if v59 {
							v65 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(6912)).wrapping_add(0) as *const u32).add(4 * r))));
							v66 = sub_r(v65, v45);
							v68 = lda_u64_o(add64(v43, splat64(600u64 as u64)), v57);
							v74 = lda_u32_o(add64(v43, add64(v68, cat_w(mul_r(splat(4u32 as u32), v66), R([vdupq_n_u32(0); 2])))), v57);
							v77 = v74;
							break 'b12;
						} else {
							v77 = splat(v7 as u32);
							break 'b12;
						}
					}
					v79 = bsl_r(v50, bsl_r(v58, splat((1i64 as i32) as u32), v77), splat((-1i64 as i32) as u32));
					v62 = v79;
					break 'b11;
				} else {
					v62 = splat((-1i64 as i32) as u32);
					break 'b11;
				}
			}
			v63 = bsl_r(v33, v62, v32);
			v54 = v63;
			break 'b8;
		} else {
			v54 = v32;
			break 'b8;
		}
	}
	return v54;
}

/// `row_before`, called.
pub(super) unsafe fn if9ead970bea6832f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v24: u8;
	let mut v25: u32;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		if ((0u32 < v13)) {
			(v18, v19, v20, v21) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				v24 = (((base_on(&v18, (v15.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v25 = (v24 as u32);
				v26 = i9c215da792f9fb2a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v18, a0, a1, v25);
				v27 = i9c215da792f9fb2a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v18, a2, a3, v25);
				v29 = ne64(v26, v27);
				v30 = and_r(v18, v29);
				v32 = bsl_r(v30, lt64s(v26, v27), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v19.wrapping_add(1u32);
					if v35 {
						if ((v44 < v13)) {
							(v18, v19, v20, v21) = (v34, v44, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v7, splat(if v11 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v1, v37);
	return bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v38);
}

/// `consolidate_places_inner`, called.
pub(super) unsafe fn ifa2c1f48de8f53de(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: u64;
	let mut v170: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v208: u64;
	let mut v210: u64;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v224: u32;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(143360);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, v62);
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
					v108 = (cx.fp as u64).wrapping_add(19968);
					v109 = (cx.fp as u64).wrapping_add(26624);
					i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v70, v73, true);
					v111 = (cx.fp as u64).wrapping_add(145920);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v118 = (cx.fp as u64).wrapping_add(33280);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v120);
					v122 = (cx.fp as u64).wrapping_add(35328);
					i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v121, v117);
					v124 = (cx.fp as u64).wrapping_add(129536);
					core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 64);
					core::ptr::copy((v122 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v128 = (((v122.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v129);
					v131 = (cx.fp as u64).wrapping_add(37632);
					v133 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v133);
					v135 = (cx.fp as u64).wrapping_add(126464);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (cx.fp as u64).wrapping_add(40960);
					if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v134, v108, v139);
					v142 = (cx.fp as u64).wrapping_add(152064);
					core::ptr::copy((v142 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v140 as u64) as *const u8, (v131 as u64) as *mut u8, 104);
					v146 = (((v140.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v148 = (((v140.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v128.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((v150 != 0u32)) {
						v156 = v148;
						break 'b12;
					} else {
						v156 = v146;
						break 'b12;
					}
				}
				'b15: {
					v157 = i7ca2e0a95151121e(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v159 = (((v135 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v164 = clt_r(v96, splat(v157.wrapping_mul(v161) as u32));
					v165 = and_r(v105, v164);
					v166 = any(&v165);
					if v166 {
						v168 = (cx.fp as u64).wrapping_add(44544);
						i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v108, v130);
						v170 = (cx.fp as u64).wrapping_add(163328);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 472);
						i28cbe55452cd7f02(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v108, v130, v168, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v176 = (((v135 as u64)) as *const u64).read_unaligned();
					v178 = (((v176.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v180 = clt_r(v96, splat(v178 as u32));
					v181 = and_r(v105, v180);
					v182 = any(&v181);
					if v182 {
						i578d589700683ddb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v181, v108, v118, v130, v96);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v187 = (cx.fp as u64).wrapping_add(59648);
					i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
					v189 = (cx.fp as u64).wrapping_add(141824);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 216);
					v191 = (((v187 as u64)) as *const u32).read_unaligned();
					v192 = (cx.fp as u64).wrapping_add(66560);
					i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
					core::ptr::copy((v189 as u64) as *const u8, (v192 as u64) as *mut u8, 216);
					v196 = (((v192.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v197 = v191.wrapping_add(v196);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v199 = (((v135 as u64)) as *const u64).read_unaligned();
					v201 = (((v199.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v204 = clt_r(v96, splat(v197.wrapping_mul(v201) as u32));
					v205 = and_r(v105, v204);
					v206 = any(&v205);
					if v206 {
						v208 = (cx.fp as u64).wrapping_add(73472);
						i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v205, v108, v130);
						v210 = (cx.fp as u64).wrapping_add(163328);
						core::ptr::copy((v210 as u64) as *const u8, (v208 as u64) as *mut u8, 472);
						ib5b92edc78a7320f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v205, v130, v131, v208, v156, v96);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v215 = (cx.fp as u64).wrapping_add(88576);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
				core::ptr::copy((v189 as u64) as *const u8, (v215 as u64) as *mut u8, 216);
				v218 = (((v215 as u64)) as *const u32).read_unaligned();
				v219 = (cx.fp as u64).wrapping_add(95488);
				i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108, v130);
				v221 = (cx.fp as u64).wrapping_add(163328);
				core::ptr::copy((v221 as u64) as *const u8, (v219 as u64) as *mut u8, 472);
				v224 = (((v219.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v228 = clt_r(v96, splat(v218.wrapping_mul(v224.wrapping_add(1u32)) as u32));
				v229 = and_r(v105, v228);
				v230 = any(&v229);
				if v230 {
					v232 = (cx.fp as u64).wrapping_add(110592);
					i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v229, v108, v130);
					core::ptr::copy((v221 as u64) as *const u8, (v232 as u64) as *mut u8, 472);
					ia1ae0aa85aa3fe61(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v229, v130, v131, v232, v156, v96);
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

/// `ic_get`, called.
pub(super) unsafe fn ifac144caab1a4296(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v17: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v123: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v251: R<4>;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v258: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: u64;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<4>;
	let mut v307: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<4>;
	let mut v340: R<4>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v357: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v367: R<4>;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<4>;
	let mut v379: R<4>;
	let mut v381: R<4>;
	let mut v382: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: u64;
	let mut v415: R<4>;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v427: R<4>;
	let mut v429: R<4>;
	let mut v430: R<4>;
	let mut v435: R<4>;
	let mut v436: R<4>;
	let mut v437: R<4>;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v456: R<4>;
	let mut v460: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v471: R<4>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v17, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u32(add64(a0, splat64(0u64 as u64)), v17);
			v38 = lda_u32(add64(a0, splat64(4u64 as u64)), v17);
			v40 = lda_u32(add64(a0, splat64(12u64 as u64)), v17);
			v42 = lda_u64(add64(a0, splat64(24u64 as u64)), v17);
			v44 = ceq_r(v36, splat(0u32 as u32));
			v45 = and_r(v17, v44);
			v46 = bic_r(v17, v45);
			v47 = any(&v46);
			if v47 {
				'b8: {
					v54 = ceq_r(v36, splat(1u32 as u32));
					v55 = and_r(v46, v54);
					v56 = any(&v55);
					if v56 {
						v59 = i4efd2b3d238d3cc9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v55, a0);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<2, 4>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<2, 4>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64_o(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 2]))), v55);
						v85 = lda_u64_o(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
						v87 = shrv64(v81, and_r(lo::<2, 4>(cat_w(v77, R([vdupq_n_u32(0); 2]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 2]))), splat(63)))), v73)), v42);
						v97 = orr_r(v45, v55);
						(v100, v101) = (v97, v96);
						break 'b8;
					} else {
						(v100, v101) = (v45, v42);
						break 'b8;
					}
				}
				v102 = bic_r(v46, v100);
				v103 = any(&v102);
				if v103 {
					'b14: {
						v106 = ceq_r(v36, splat(2u32 as u32));
						v107 = and_r(v102, v106);
						v108 = any(&v107);
						if v108 {
							v112 = lda_u32(add64(a0, splat64(16u64 as u64)), v107);
							(v120, v121, v122) = (v107, v112, splat(0u32 as u32));
							'l13: loop {
								'b21: {
									v123 = any(&v120);
									if v123 {
										v168 = cgt_r(sub_r(v121, v122), splat(1u32 as u32));
										v169 = and_r(v120, v168);
										v170 = any(&v169);
										if v170 {
											v174 = R(core::array::from_fn(|r| vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1))));
											v175 = if227ee97105a20ec(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v169, a0, v174);
											v177 = cle_r(v175, a1);
											v178 = and_r(v169, v177);
											v179 = bic_r(v169, v177);
											v180 = bsl_r(v178, v174, v122);
											v181 = bsl_r(v179, v174, v121);
											v182 = bic_r(v169, v100);
											(v120, v121, v122) = (v182, v181, v180);
											continue 'l13;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								}
								v125 = bic_r(v107, v100);
								v126 = i4efd2b3d238d3cc9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v125, a0);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 2]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<2, 4>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<2, 4>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64_o(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 2]))), v125);
								v152 = lda_u64_o(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
								v154 = shrv64(v148, and_r(lo::<2, 4>(cat_w(v144, R([vdupq_n_u32(0); 2]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 2]))), splat(63)))), v140)), v101);
								v164 = orr_r(v100, v125);
								(v115, v116) = (v164, v163);
								break 'b14;
							}
						} else {
							(v115, v116) = (v100, v101);
							break 'b14;
						}
					}
					v117 = bic_r(v102, v115);
					v118 = any(&v117);
					if v118 {
						'b26: {
							v186 = ceq_r(v36, splat(3u32 as u32));
							v187 = and_r(v117, v186);
							v188 = any(&v187);
							if v188 {
								'b27: {
									v192 = ceq_r(v38, splat(0u32 as u32));
									v193 = bic_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										v202 = i4efd2b3d238d3cc9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v193, a0);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 2]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 2]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<2, 4>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<2, 4>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64_o(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 2]))), v193);
										v226 = lda_u64_o(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
										v228 = shrv64(v222, and_r(lo::<2, 4>(cat_w(v218, R([vdupq_n_u32(0); 2]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 2]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = v240;
								v242 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v243 = v241;
								v246 = mul64(v242, cat_w((lo::<2, 4>(v243)), R([vdupq_n_u32(0); 2])));
								v247 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v251 = shl64(mul64(v247, sar64(v243, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v255 = add64(v42, add64(v251, shr64(v246, (16u64 as u32) % 64)));
								v257 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v258 = add64(v255, v257);
								v261 = bsl_w(v187, add64(v258, v238), v116);
								v262 = orr_r(v115, v187);
								(v197, v198) = (v262, v261);
								break 'b26;
							} else {
								(v197, v198) = (v115, v116);
								break 'b26;
							}
						}
						v199 = bic_r(v117, v197);
						v200 = any(&v199);
						if v200 {
							'b32: {
								v265 = ceq_r(v36, splat(4u32 as u32));
								v266 = and_r(v199, v265);
								v267 = any(&v266);
								if v267 {
									v270 = i1ee9afb4665503b4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v271 = v270;
									v272 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
									v274 = lda_u32(add64(a0, splat64(16u64 as u64)), v266);
									v275 = cat_w(v274, R([vdupq_n_u32(0); 2]));
									v276 = cat_w(v38, R([vdupq_n_u32(0); 2]));
									v281 = mul64(add64(shr64(add64(mul64(v275, v276), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v282 = v271;
									v283 = cat_w(v272, R([vdupq_n_u32(0); 2]));
									v284 = mul64(v283, v276);
									v286 = ceq_r(v38, splat(0u32 as u32));
									v287 = bic_r(v266, v286);
									v289 = cge_r(v38, splat(64u32 as u32));
									v290 = bic_r(v287, v289);
									v291 = (!0u64);
									v295 = bsl_w(v287, bsl_w(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v276), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v297 = lo::<2, 4>(shr64(v284, (6u64 as u32) % 64));
									v299 = lo::<2, 4>(and_r(v284, splat64(63u64 as u64)));
									v300 = mul_r(splat(8u32 as u32), v297);
									v303 = lda_u64_o(add64(v282, cat_w(v300, R([vdupq_n_u32(0); 2]))), v266);
									v307 = lda_u64_o(add64(v282, cat_w(add_r(v300, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v309 = shrv64(v303, and_r(lo::<2, 4>(cat_w(v299, R([vdupq_n_u32(0); 2]))), splat(63)));
									v310 = shl64(v307, (1u64 as u32) % 64);
									v315 = and_r(orr_r(v309, shlv64(v310, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v299), R([vdupq_n_u32(0); 2]))), splat(63)))), v295);
									v316 = cat_w(v40, R([vdupq_n_u32(0); 2]));
									v318 = add64(v281, mul64(v283, v316));
									v320 = ceq_r(v40, splat(0u32 as u32));
									v321 = bic_r(v266, v320);
									v323 = cge_r(v40, splat(64u32 as u32));
									v324 = bic_r(v321, v323);
									v328 = bsl_w(v321, bsl_w(v324, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v316), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v330 = lo::<2, 4>(shr64(v318, (6u64 as u32) % 64));
									v332 = lo::<2, 4>(and_r(v318, splat64(63u64 as u64)));
									v333 = mul_r(splat(8u32 as u32), v330);
									v336 = lda_u64_o(add64(v282, cat_w(v333, R([vdupq_n_u32(0); 2]))), v266);
									v340 = lda_u64_o(add64(v282, cat_w(add_r(v333, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v342 = shrv64(v336, and_r(lo::<2, 4>(cat_w(v332, R([vdupq_n_u32(0); 2]))), splat(63)));
									v343 = shl64(v340, (1u64 as u32) % 64);
									v348 = and_r(orr_r(v342, shlv64(v343, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v332), R([vdupq_n_u32(0); 2]))), splat(63)))), v328);
									v350 = lo::<2, 4>(and_r(v348, splat64(127u64 as u64)));
									v351 = i4efd2b3d238d3cc9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v352 = shr64(v348, (7u64 as u32) % 64);
									v354 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
									v355 = cat_w(v350, R([vdupq_n_u32(0); 2]));
									v357 = add64(v352, mul64(v354, v355));
									v359 = ceq_r(v350, splat(0u32 as u32));
									v360 = bic_r(v266, v359);
									v362 = cge_r(v350, splat(64u32 as u32));
									v363 = bic_r(v360, v362);
									v367 = bsl_w(v360, bsl_w(v363, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v355), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v369 = lo::<2, 4>(shr64(v357, (6u64 as u32) % 64));
									v371 = lo::<2, 4>(and_r(v357, splat64(63u64 as u64)));
									v372 = mul_r(splat(8u32 as u32), v369);
									v375 = lda_u64_o(add64(v351, cat_w(v372, R([vdupq_n_u32(0); 2]))), v266);
									v379 = lda_u64_o(add64(v351, cat_w(add_r(v372, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
									v381 = shrv64(v375, and_r(lo::<2, 4>(cat_w(v371, R([vdupq_n_u32(0); 2]))), splat(63)));
									v382 = shl64(v379, (1u64 as u32) % 64);
									v387 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v371), R([vdupq_n_u32(0); 2]))), splat(63)))), v367);
									v389 = add64(v42, v315);
									v392 = bsl_w(v266, add64(v389, v387), v198);
									v393 = orr_r(v197, v266);
									(v396, v397) = (v393, v392);
									break 'b32;
								} else {
									(v396, v397) = (v197, v198);
									break 'b32;
								}
							}
							v398 = bic_r(v199, v396);
							v399 = any(&v398);
							if v399 {
								v401 = i4efd2b3d238d3cc9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v402 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v403 = cat_w(v40, R([vdupq_n_u32(0); 2]));
								v404 = mul64(v402, v403);
								v406 = ceq_r(v40, splat(0u32 as u32));
								v407 = bic_r(v398, v406);
								v409 = cge_r(v40, splat(64u32 as u32));
								v410 = bic_r(v407, v409);
								v411 = (!0u64);
								v415 = bsl_w(v407, bsl_w(v410, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v403), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v417 = lo::<2, 4>(shr64(v404, (6u64 as u32) % 64));
								v419 = lo::<2, 4>(and_r(v404, splat64(63u64 as u64)));
								v420 = mul_r(splat(8u32 as u32), v417);
								v423 = lda_u64_o(add64(v401, cat_w(v420, R([vdupq_n_u32(0); 2]))), v398);
								v427 = lda_u64_o(add64(v401, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v398);
								v429 = shrv64(v423, and_r(lo::<2, 4>(cat_w(v419, R([vdupq_n_u32(0); 2]))), splat(63)));
								v430 = shl64(v427, (1u64 as u32) % 64);
								v435 = and_r(orr_r(v429, shlv64(v430, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v419), R([vdupq_n_u32(0); 2]))), splat(63)))), v415);
								v436 = i1ee9afb4665503b4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v437 = cat_w(v38, R([vdupq_n_u32(0); 2]));
								v438 = mul64(v435, v437);
								v440 = ceq_r(v38, splat(0u32 as u32));
								v441 = bic_r(v398, v440);
								v443 = cge_r(v38, splat(64u32 as u32));
								v444 = bic_r(v441, v443);
								v448 = bsl_w(v441, bsl_w(v444, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v437), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v450 = lo::<2, 4>(shr64(v438, (6u64 as u32) % 64));
								v452 = lo::<2, 4>(and_r(v438, splat64(63u64 as u64)));
								v453 = mul_r(splat(8u32 as u32), v450);
								v456 = lda_u64_o(add64(v436, cat_w(v453, R([vdupq_n_u32(0); 2]))), v398);
								v460 = lda_u64_o(add64(v436, cat_w(add_r(v453, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v398);
								v462 = shrv64(v456, and_r(lo::<2, 4>(cat_w(v452, R([vdupq_n_u32(0); 2]))), splat(63)));
								v463 = shl64(v460, (1u64 as u32) % 64);
								v471 = bsl_w(v398, add64(v42, and_r(orr_r(v462, shlv64(v463, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v452), R([vdupq_n_u32(0); 2]))), splat(63)))), v448)), v397);
								v51 = v471;
								break 'b5;
							} else {
								v51 = v397;
								break 'b5;
							}
						} else {
							v51 = v198;
							break 'b5;
						}
					} else {
						v51 = v116;
						break 'b5;
					}
				} else {
					v51 = v101;
					break 'b5;
				}
			} else {
				v51 = v42;
				break 'b5;
			}
		} else {
			v49 = i461f993752c3710f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, v29, a1);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `state_live`, called.
pub(super) unsafe fn ifac2ce3d748348e7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v5 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (cx.fp as u64).wrapping_add(6400);
			i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
			v10 = (cx.fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = i51f6d8c61254d7a9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `enc_of`, called.
pub(super) unsafe fn ifad3c780efe13f73(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	'b3: {
		v1 = k;
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v17 = (cx.fp as u64).wrapping_add(12288);
		v18 = (cx.fp as u64).wrapping_add(23552);
		i1c97078f3b865afd(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
		v20 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 240);
		core::ptr::copy((v18 as u64) as *const u8, (v17 as u64) as *mut u8, 240);
		v23 = v17.wrapping_add(240u64);
		core::ptr::copy((a3 as u64) as *const u8, (v23 as u64) as *mut u8, 104);
		v26 = (((v12.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0u32)) {
			v31 = v16;
			break 'b3;
		} else {
			v31 = v14;
			break 'b3;
		}
	}
	v32 = (cx.fp as u64).wrapping_add(31232);
	v33 = v32.wrapping_add(0u64);
	v34 = v17.wrapping_add(0u64);
	core::ptr::copy((v34 as u64) as *const u8, (v33 as u64) as *mut u8, 240);
	v36 = v32.wrapping_add(240u64);
	core::ptr::copy((v23 as u64) as *const u8, (v36 as u64) as *mut u8, 104);
	(((v32.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(v31);
	return ;
}

/// `rr_number`, called.
pub(super) unsafe fn ifada053703fe3b27(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<4>;
	let mut v116: bool;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	'b5: {
		v5 = k;
		v132 = fla((cx.fp as u64).wrapping_add(0), 4);
		v133 = (cx.fp as u64).wrapping_add(0);
		v134 = a2.wrapping_sub(v133);
		v135 = add64(v132, splat64(v134 as u64));
		v20 = i80097852a61c8fac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
		v23 = cne_r(and_r(v20, splat(65535u32 as u32)), splat(44u32 as u32));
		v24 = and_r(v5, v23);
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = fla((cx.fp as u64).wrapping_add(1536), 24);
			i06acda903855a335(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v25, a0, a1);
			v30 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v25, 24);
			v33 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v35 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v37 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v38 = clt_r(v35, v37);
			v39 = v38;
			v40 = and_r(v25, v39);
			v42 = add64(v33, cat_w(v35, R([vdupq_n_u32(0); 2])));
			v43 = lda_u8(v42, v40);
			v46 = and_r(v38, ceq_r(v43, splat((45i64 as i32) as u32)));
			v47 = lda_u8(v42, v40);
			v49 = ceq_r(v47, splat((45i64 as i32) as u32));
			v50 = v49;
			v51 = bic_r(v40, v50);
			v52 = lda_u8(v42, v51);
			v57 = and_r(v38, orr_r(v49, ceq_r(v52, splat((43i64 as i32) as u32))));
			v58 = and_r(v25, v57);
			v60 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
			v62 = ceq_r(v60, v37);
			v63 = and_r(v25, v62);
			v64 = orr_r(v24, v63);
			v65 = bic_r(v25, v64);
			v66 = any(&v65);
			if v66 {
				v71 = v46;
				v72 = bic_r(v65, v71);
				v73 = bsl_w(v72, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v76, v77, v78, v79, v80) = (v65, v60, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v64);
				'l6: loop {
					'b11: {
						v81 = any(&v76);
						if v81 {
							v90 = clt_r(v77, v37);
							v91 = and_r(v76, v90);
							v92 = any(&v91);
							if v92 {
								v97 = lda_u8(add64(v33, cat_w(v77, R([vdupq_n_u32(0); 2]))), v91);
								v99 = sub_r(v97, splat(48u32 as u32));
								v100 = cgt_r(v99, splat(9u32 as u32));
								v101 = v100;
								v102 = bic_r(v91, v101);
								v103 = cat_w(v99, R([vdupq_n_u32(0); 2]));
								v104 = sub64(v73, v103);
								v108 = orr_r(v100, lt64(({ let w0 = l64(v104); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v78));
								v109 = and_r(v91, v108);
								v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v79);
								v111 = orr_r(v80, v109);
								v112 = bic_r(v91, v111);
								v115 = bsl_w(v112, add64(mul64(v78, splat64(10u64 as u64)), v103), v78);
								v116 = any(&v112);
								if v116 {
									v120 = bsl_r(v112, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78, v79, v80) = (v112, v120, v115, v110, v111);
									continue 'l6;
								} else {
									(v83, v84, v85) = (v111, v115, v110);
									break 'b11;
								}
							} else {
								(v83, v84, v85) = (v80, v78, v79);
								break 'b11;
							}
						} else {
							(v83, v84, v85) = (v80, v78, v79);
							break 'b11;
						}
					}
					v86 = bic_r(v65, v83);
					v87 = any(&v86);
					if v87 {
						v123 = bic_r(v86, v71);
						v125 = sub64(splat64(0u64 as u64), v84);
						{ let v: R<4> = bsl_w(v123, v84, v125); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v86, lo, o); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v86, hi, o); for r in 0..2 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						v129 = bsl_r(v86, splat(if true { u32::MAX } else { 0 }), v85);
						v69 = v129;
						break 'b5;
					} else {
						v69 = v85;
						break 'b5;
					}
				}
			} else {
				v69 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v69;
}

/// `sk_group_add_own_rows`, called.
pub(super) unsafe fn ifade1ade44d9c951(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: i64;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = i647eca984710b967(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, v10, a2);
			i6c53a7d2271ffafb(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
						continue 'l3;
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

/// `semi_change_header_items_inner`, called.
pub(super) unsafe fn ifae6cf90379fd552(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v114 = (words2(v113)[first(&v53) & 7] != 0);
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
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

