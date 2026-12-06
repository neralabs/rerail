//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `phase_pscan`, called.
pub(super) unsafe extern "C" fn i3e2d926cf7523bc4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64, a5: u64) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v51: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v98: R<2>;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v89: u32;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v17.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v25)) {
			(v28, v29, v30) = (0u32, splat(v11 as u32), splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v31 = add_r(splat(v28 as u32), a2);
					v33 = clt_r(v31, splat(v25 as u32));
					v34 = and_r(v3, v33);
					v35 = bic_r(v3, v33);
					v36 = mul_r(splat(4u32 as u32), v31);
					v37 = add_r(splat(v19 as u32), v36);
					v40 = ld_u32(base_on(&v34, 0u64.wrapping_add((v17 as u64))), ix_on(v34, v37), 1);
					v42 = bsl_r(v35, splat(0u32 as u32), bsl_r(v34, v40, v29));
					v43 = fla((fp as u64).wrapping_add(4608), 8);
					v44 = fla((fp as u64).wrapping_add(4864), 4);
					i2b9c99b53d268848(cx, fp.wrapping_add(5632), v3[0], v3[1], v42[0], v42[1], a2[0], a2[1], a3, a4);
					v46 = fla((fp as u64).wrapping_add(8704), 8);
					cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8704), &v3, 8);
					v49 = any(&v34);
					if v49 {
						'b12: {
							v61 = cne_r(v42, splat(0u32 as u32));
							v62 = and_r(v34, v61);
							v63 = any(&v62);
							if v63 {
								v71 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
								v74 = add_r(splat(v21 as u32), mul_r(splat(4u32 as u32), add_r(v30, v71)));
								{ let i = words2(v74); stj_u32(v62, v31, |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b12;
							} else {
								break 'b12;
							}
						}
						v80 = add_r(splat(v23 as u32), v36);
						v82 = add64(splat64(v17 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
						v83 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
						{ let i = words2(v80); stj_u32(v34, sub_r(add_r(add_r(v30, v83), v42), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v66 = fla((fp as u64).wrapping_add(4612), 8);
				v67 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
				v68 = add_r(v30, v67);
				v69 = any(&v3);
				if v69 {
					v89 = v28.wrapping_add(a3);
					if v69 {
						if ((v89 < v25)) {
							(v28, v29, v30) = (v89, v42, v68);
							continue 'l3;
						} else {
							v51 = v68;
							break 'b4;
						}
					} else {
						v51 = v68;
						break 'b4;
					}
				} else {
					v51 = v68;
					break 'b4;
				}
			}
		} else {
			v51 = splat(0u32 as u32);
			break 'b4;
		}
	}
	v53 = cne_r(a2, splat(0u32 as u32));
	v54 = and_r(v3, v53);
	v55 = bic_r(v3, v54);
	v56 = any(&v55);
	if v56 {
		v98 = add_r(splat(v21 as u32), mul_r(splat(4u32 as u32), v51));
		stg_u32_o((0u64.wrapping_add((v17 as u64))) as *mut u8, v98, 1, v55, splat(v25 as u32));
		(((v17.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned((words2(v51)[last(&v55)] as u32));
		v105 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		v106 = (v105 as u32);
		v107 = (words2(v51)[first(&v55) & 7] as u32);
		v108 = i0b8f217ad3dd1fff(cx, fp.wrapping_add(5632), v55[0], v55[1], a1, a5, 1u32, v106, v107);
		return ;
	} else {
		return ;
	}
}

/// `enc_b`, called.
pub(super) unsafe extern "C" fn i3e6fda18110a6188(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = a3;
		v10 = and_r(v1, v9);
		v11 = lda_u32(a1, v10);
		v14 = and_r(a3, ceq_r(v11, splat(0u32 as u32)));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = lda_u32(add64(a1, splat64(16u64 as u64)), v15);
			v22 = { let c0: R<2> = add_r(v20, a2); ic62edccc17bb4282(cx, fp.wrapping_add(13312), v15[0], v15[1], a0, c0[0], c0[1], 0u32) };
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v25);
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe extern "C" fn i3f360846a257e6eb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v5: R<2>;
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
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: u32;
	let mut v118: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(38400), v5[0], v5[1]);
	v51 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(38400), v5[0], v5[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38400), v5[0], v5[1], v54);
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
				v100 = (fp as u64).wrapping_add(19968);
				v101 = (fp as u64).wrapping_add(26624);
				i7da6701b559a7de3(cx, fp.wrapping_add(38400), v97[0], v97[1], v48, v62, v65, true);
				v103 = (fp as u64).wrapping_add(57856);
				core::ptr::copy((v103 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				core::ptr::copy((v103 as u64) as *const u8, (v100 as u64) as *mut u8, 208);
				v107 = (((v101.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v108 = (fp as u64).wrapping_add(33280);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ie1a04c412fb097b9(cx, fp.wrapping_add(38400), v97[0], v97[1], v48, v110);
				v112 = (fp as u64).wrapping_add(35328);
				i9bfe04c43c9cc5c3(cx, fp.wrapping_add(38400), v97[0], v97[1], v111, v107);
				v114 = (fp as u64).wrapping_add(41472);
				core::ptr::copy((v114 as u64) as *const u8, (v108 as u64) as *mut u8, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ie1a04c412fb097b9(cx, fp.wrapping_add(38400), v97[0], v97[1], v48, v117);
				i15519931cd59bad7(cx, fp.wrapping_add(38400), v97[0], v97[1], v100, v108, v88[0], v88[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `phase_pstarts`, called.
pub(super) unsafe extern "C" fn i3f396b6fd1685c4d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i432148b7fa26de5d(cx, fp.wrapping_add(9728), v17[0], v17[1], a0, a1, a2[0], a2[1]);
			v22 = { let c0: R<2> = sub_r(a2, splat(1u32 as u32)); i432148b7fa26de5d(cx, fp.wrapping_add(9728), v17[0], v17[1], a0, a1, c0[0], c0[1]) };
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
	stg_u32_o((0u64.wrapping_add((v8 as u64))) as *mut u8, v12, 1, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `phase_dscan`, called.
pub(super) unsafe extern "C" fn i3fa39da9b2be6a2e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v52: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v65: R<4>;
	let mut v66: bool;
	let mut v68: u32;
	'b4: {
		v2 = k;
		v11 = 0u64;
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = (((a1 as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v21 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v24 = v21.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		if ((0u32 < v24)) {
			(v27, v28, v29) = (0u32, splat64(v11 as u64), splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v30 = add_r(splat(v27 as u32), a2);
					v32 = clt_r(v30, splat(v24 as u32));
					v33 = and_r(v2, v32);
					v34 = bic_r(v2, v32);
					v36 = add_r(splat(v19 as u32), mul_r(splat(8u32 as u32), v30));
					v38 = add64(splat64(v17 as u64), cat_w(v36, R([vdupq_n_u32(0); 2])));
					v39 = ld_u64(base_on(&v33, 0u64.wrapping_add((v17 as u64))), ix_on(v33, v36), 1);
					v41 = bsl_w(v34, splat64(0u64 as u64), bsl_w(v33, v39, v28));
					v42 = fla((fp as u64).wrapping_add(7936), 4);
					i88dab4dd214991a9(cx, fp.wrapping_add(9216), v2[0], v2[1], v41[0], v41[1], v41[2], v41[3], a2[0], a2[1], a3, a4);
					v44 = fla((fp as u64).wrapping_add(12288), 4);
					cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(12288), &v2, 16);
					v47 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v49 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
					v50 = any(&v33);
					if v50 {
						{ let i = words2(v36); stj_u64(v33, add64(v29, v47), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b9;
					} else {
						break 'b9;
					}
				}
				v65 = add64(v29, v49);
				v66 = any(&v2);
				if v66 {
					v68 = v27.wrapping_add(a3);
					if v66 {
						if ((v68 < v24)) {
							(v27, v28, v29) = (v68, v41, v65);
							continue 'l3;
						} else {
							v52 = v65;
							break 'b4;
						}
					} else {
						v52 = v65;
						break 'b4;
					}
				} else {
					v52 = v65;
					break 'b4;
				}
			}
		} else {
			v52 = splat64(0u64 as u64);
			break 'b4;
		}
	}
	v54 = cne_r(a2, splat(0u32 as u32));
	v55 = and_r(v2, v54);
	v56 = bic_r(v2, v55);
	v57 = any(&v56);
	if v57 {
		(((v17.wrapping_add(((v19.wrapping_add(8u32.wrapping_mul(v24)) as u64))) as u64)) as *mut u64).write_unaligned((l64(v52)[last(&v56)] as u64));
		(((v16.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned((l64(v52)[last(&v56)] as u64));
		return ;
	} else {
		return ;
	}
}

/// `seq_b`, called.
pub(super) unsafe extern "C" fn i3fbbd9dd7857d601(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32_o(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((fp as u64).wrapping_add(5120), 32);
	stj_u32(v0, v28, |j| (((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v47, |j| (((fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v57, |j| (((fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `wave_head_size_items`'s chunk of every lane.
pub(super) unsafe fn i3ff55cc3aee94815(cx: Cx) {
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
	idd97a1d1611b1698(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `stats_of`, called.
pub(super) unsafe extern "C" fn i40030edd8d2e9649(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v60: u32;
	let mut v70: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: u64;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(6912);
	v23 = v22.wrapping_add(40u64);
	v24 = (fp as u64).wrapping_add(16128);
	if0e7a344a346ec08(cx, fp.wrapping_add(33280), v4[0], v4[1], a0, a1);
	v26 = (fp as u64).wrapping_add(50176);
	core::ptr::copy((v26 as u64) as *const u8, (v23 as u64) as *mut u8, 240);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v22 as u64)) as *mut u32).write_unaligned(((v30 as u32)));
	v33 = (fp as u64).wrapping_add(6916);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(((v35 as u32)));
	v38 = (fp as u64).wrapping_add(6920);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
	v43 = (fp as u64).wrapping_add(6924);
	(((v43 as u64)) as *mut u32).write_unaligned(v21);
	v45 = (fp as u64).wrapping_add(6928);
	(((v45 as u64)) as *mut u32).write_unaligned(6u32);
	v47 = (fp as u64).wrapping_add(6932);
	(((v47 as u64)) as *mut u32).write_unaligned(2u32);
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = v22.wrapping_add(24u64);
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = v51.wrapping_add(v53);
			if ((v50 == 0u32)) {
				v60 = i6c5e93c4691d1d53(cx, fp.wrapping_add(33280), v4[0], v4[1], v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = (((v22.wrapping_add(v53) as u64)) as *const u32).read_unaligned();
				v68 = (((a1.wrapping_add(((v63.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			(((v54 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v57 = (fp as u64).wrapping_add(24064);
		core::ptr::copy((v22 as u64) as *const u8, (v57 as u64) as *mut u8, 280);
		return ;
	}
}

/// `enc_of`, called.
pub(super) unsafe extern "C" fn i402566d93651d4cf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64) {
	let k = R([k_0, k_1]);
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
		v17 = (fp as u64).wrapping_add(12288);
		v18 = (fp as u64).wrapping_add(23552);
		if0e7a344a346ec08(cx, fp.wrapping_add(42496), v1[0], v1[1], a0, a2);
		v20 = (fp as u64).wrapping_add(59392);
		core::ptr::copy((v20 as u64) as *const u8, (v17 as u64) as *mut u8, 240);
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
	v32 = (fp as u64).wrapping_add(31232);
	v33 = v32.wrapping_add(0u64);
	v34 = v17.wrapping_add(0u64);
	core::ptr::copy((v34 as u64) as *const u8, (v33 as u64) as *mut u8, 240);
	v36 = v32.wrapping_add(240u64);
	core::ptr::copy((v23 as u64) as *const u8, (v36 as u64) as *mut u8, 104);
	(((v32.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(v31);
	return ;
}

/// `gone_one`, called.
pub(super) unsafe extern "C" fn i407aca21efba5a5b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: R<2>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = i873c2af8260cc5fd(cx, fp.wrapping_add(8192), v0[0], v0[1], a0, a1, a2[0], a2[1], a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i93202d313c01cab6(cx, fp.wrapping_add(8192), v0[0], v0[1], a0, a1, a2[0], a2[1], a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `square_map`'s chunk of every lane.
pub(super) unsafe fn i40866ff144c83479(cx: Cx) {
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
	icd5ad0c979b03942(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `square_map`'s chunk of every lane.
pub(super) unsafe fn i4096a9a27e149d8d(cx: Cx) {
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
	i3d36e9e8e68981f3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `semi_change_header_items`'s chunk of every lane.
pub(super) unsafe fn i40aa6de0b3808283(cx: Cx) {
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
	i08187b14d3295909(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `enc_raw`, called.
pub(super) unsafe extern "C" fn i40dc77a1af133dbe(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v38: i64;
	let mut v42: i64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: i64;
	let mut v50: u32;
	let mut v51: i64;
	let mut v61: i64;
	let mut v70: u32;
	let mut v71: i64;
	'b3: {
		v0 = k;
		v18 = (((a1 as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 0u32)) {
			v38 = i313e5cdf1ebdb10c(cx, fp.wrapping_add(13312), v0[0], v0[1], a0, v20.wrapping_add(a2), v22);
			v42 = v38;
			break 'b3;
		} else {
			if ((v18 == 1u32)) {
				v44 = i195d148639e8d805(cx, fp.wrapping_add(13312), v0[0], v0[1], a0, v24, a2);
				v45 = i72bd78d93b9165bb(cx, fp.wrapping_add(13312), v0[0], v0[1], v26, v24);
				v46 = i313e5cdf1ebdb10c(cx, fp.wrapping_add(13312), v0[0], v0[1], a0, v44, v45);
				v42 = v46;
				break 'b3;
			} else {
				if ((v18 == 2u32)) {
					v50 = i195d148639e8d805(cx, fp.wrapping_add(13312), v0[0], v0[1], a0, v24, a2);
					v51 = (v50 as i64);
					v42 = v51;
					break 'b3;
				} else {
					if ((v18 == 3u32)) {
						v61 = (((v28.wrapping_add(((v30.wrapping_add(8u32.wrapping_mul(v24.wrapping_mul(v32).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v42 = v61;
						break 'b3;
					} else {
						v70 = (((v28.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v24.wrapping_mul(v32.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = (v70 as i64);
						v42 = v71;
						break 'b3;
					}
				}
			}
		}
	}
	return v42;
}

/// `wv_xemit`, called.
pub(super) unsafe extern "C" fn i40dd1dce74d81baa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(a6, a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			i5f6287f5ee350f73(cx, fp.wrapping_add(10240), v1[0], v1[1], v15, a1[0], a1[1], a5, v20[0], v20[1], a4[0], a4[1], v24[0], v24[1], a3[0], a3[1]);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `wv_given`, called.
pub(super) unsafe extern "C" fn i412101878ca17cce(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v27: i64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: u32;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v98: u32;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: bool;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: u32;
	'b3: {
		v4 = k;
		v12 = 0u32;
		v27 = 0i64;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = add_r(a3, splat(4u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v4, v34), 1);
		v38 = id06194fd876db309(cx, fp.wrapping_add(10752), v4[0], v4[1], v29, v37[0], v37[1]);
		v39 = ceq_r(v38, splat(4294967295u32 as u32));
		v40 = v39;
		v41 = bic_r(v4, v40);
		v42 = any(&v41);
		if v42 {
			v45 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v45 as u32), a1), splat(1u32 as u32))));
			v52 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v41, v49), 1);
			v56 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v52), splat(0u32 as u32))));
			v59 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v41, v56), 1);
			v61 = bsl_r(v41, cne_r(v59, v38), v39);
			v64 = v61;
			break 'b3;
		} else {
			v64 = v39;
			break 'b3;
		}
	}
	'b6: {
		v65 = v64;
		v66 = bic_r(v4, v65);
		v67 = any(&v66);
		if v67 {
			v69 = a0.wrapping_add(200u64);
			v71 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v75 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v71 as u32), a1), splat(1u32 as u32))));
			v78 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v66, v75), 1);
			v79 = id94da424fdd57e45(cx, fp.wrapping_add(10752), v66[0], v66[1], v69, v78[0], v78[1]);
			v81 = bsl_r(v66, ceq_r(v79, R([vdupq_n_u32(0); 2])), v64);
			v84 = v81;
			break 'b6;
		} else {
			v84 = v64;
			break 'b6;
		}
	}
	'b11: {
		v85 = v84;
		v86 = and_r(v4, v85);
		v87 = bic_r(v4, v86);
		v88 = any(&v87);
		if v88 {
			v93 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v38), splat(2u32 as u32))));
			v96 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v87, v93), 1);
			v98 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v102 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v98 as u32), a1), splat(4u32 as u32))));
			v105 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v87, v102), 1);
			v107 = ceq_r(v96, splat(4294967295u32 as u32));
			v108 = and_r(v87, v107);
			v109 = orr_r(v86, v108);
			v110 = bic_r(v87, v109);
			v111 = any(&v110);
			if v111 {
				(v118, v119, v120, v121, v122, v123, v124) = (v110, 0u32, splat(v12 as u32), splat(v12 as u32), splat(if false { u32::MAX } else { 0 }), v109, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v125 = any(&v118);
						if v125 {
							v132 = add_r(a3, splat(8u32 as u32));
							v135 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v118, v132), 1);
							v136 = bsl_r(v118, v135, v120);
							v138 = clt_r(splat(v119 as u32), v136);
							v139 = and_r(v118, v138);
							v140 = any(&v139);
							if v140 {
								'b20: {
									v147 = bsl_r(v139, add_r(a3, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v119))) as u32)), v121);
									v150 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v139, v147), 1);
									v151 = ceq_r(v150, splat(3u32 as u32));
									v152 = v151;
									v153 = and_r(v139, v152);
									v154 = any(&v153);
									if v154 {
										v157 = i0e783ed24a2d136a(cx, fp.wrapping_add(10752), v153[0], v153[1], a0, v29, v38[0], v38[1], v96[0], v96[1], v105[0], v105[1], v119);
										v158 = add_r(v147, splat(4u32 as u32));
										v161 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v153, v158), 1);
										v164 = { let c0: R<2> = and_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)); i339e54bc51abe219(cx, fp.wrapping_add(10752), v153[0], v153[1], a0, v29, v38[0], v38[1], v96[0], v96[1], v105[0], v105[1], c0[0], c0[1]) };
										v166 = bsl_r(v153, ne64(v157, v164), v151);
										v169 = v166;
										break 'b20;
									} else {
										v169 = v151;
										break 'b20;
									}
								}
								'b25: {
									v170 = v169;
									v171 = and_r(v139, v170);
									v172 = bsl_r(v171, splat(if false { u32::MAX } else { 0 }), v122);
									v173 = orr_r(v123, v171);
									v174 = bic_r(v139, v173);
									v175 = any(&v174);
									if v175 {
										'b26: {
											v177 = ceq_r(v150, splat(4u32 as u32));
											v179 = orr_r(v177, ceq_r(v150, splat(5u32 as u32)));
											v180 = v179;
											v181 = and_r(v174, v180);
											v182 = any(&v181);
											if v182 {
												v191 = i0e783ed24a2d136a(cx, fp.wrapping_add(10752), v181[0], v181[1], a0, v29, v38[0], v38[1], v96[0], v96[1], v105[0], v105[1], v119);
												v192 = add_r(v147, splat(8u32 as u32));
												v195 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v181, v192), 1);
												v196 = cat_w(v195, R([vdupq_n_u32(0); 2]));
												v197 = add_r(v147, splat(12u32 as u32));
												v200 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v181, v197), 1);
												v205 = bsl_w(v181, orr_r(v196, shl64(cat_w(v200, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v124);
												v207 = bsl_r(v181, ne64(v191, v205), v179);
												(v210, v211) = (v207, v205);
												break 'b26;
											} else {
												(v210, v211) = (v179, v124);
												break 'b26;
											}
										}
										v212 = v210;
										v213 = and_r(v174, v212);
										v214 = bsl_r(v213, splat(if false { u32::MAX } else { 0 }), v172);
										v215 = orr_r(v173, v213);
										(v185, v186, v187) = (v215, v214, v211);
										break 'b25;
									} else {
										(v185, v186, v187) = (v173, v172, v124);
										break 'b25;
									}
								}
								v188 = bic_r(v139, v185);
								v189 = any(&v188);
								if v189 {
									v217 = v119.wrapping_add(1u32);
									(v118, v119, v120, v121, v122, v123, v124) = (v188, v217, v136, v147, v186, v185, v187);
									continue 'l12;
								} else {
									(v127, v128) = (v185, v186);
									break 'b17;
								}
							} else {
								(v127, v128) = (v123, v122);
								break 'b17;
							}
						} else {
							(v127, v128) = (v123, v122);
							break 'b17;
						}
					}
					v129 = bic_r(v110, v127);
					v130 = bsl_r(v129, splat(if true { u32::MAX } else { 0 }), v128);
					v114 = v130;
					break 'b11;
				}
			} else {
				v114 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v114 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v114;
}

/// `clif_f16_checkpoint`, called.
pub(super) unsafe extern "C" fn i412671f38208b18b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	v3 = k;
	v13 = i5176a7ebfd061ffb(cx, fp.wrapping_add(2048), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 3u32);
	v15 = { let c0: R<2> = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))); if852c4e8c434f322(cx, fp.wrapping_add(2048), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 4u32, c0[0], c0[1]) };
	v20 = { let c0: R<2> = mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v13); idb86b833c9d4c261(cx, fp.wrapping_add(4096), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], v15[0], v15[1], c0[0], c0[1], 8u32) };
	v22 = cge_r(v13, splat(8u32 as u32));
	v23 = bic_r(v3, v22);
	v24 = (!0u64);
	return and_r(v20, bsl_w(v23, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v13, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v24 as u64)));
}

/// `semi_key`, called.
pub(super) unsafe extern "C" fn i413f8cded06b9771(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v26: R<4>;
	let mut v27: u64;
	let mut v29: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v2 = k;
		v26 = fla((fp as u64).wrapping_add(0), 4);
		v27 = (fp as u64).wrapping_add(0);
		v29 = add64(v26, splat64(a4.wrapping_sub(v27) as u64));
		v11 = ic57b8cbf137537da(cx, fp.wrapping_add(7168), v2[0], v2[1], a0, a1, a2, true, a3[0], a3[1], a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = ic57b8cbf137537da(cx, fp.wrapping_add(7168), v14[0], v14[1], a0, a1, a2, false, a3[0], a3[1], a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `ord_of`, called.
pub(super) unsafe extern "C" fn i417d1a02b1ff801e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<4>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v73: R<4>;
	let mut v75: u64;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<4>;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ie1a04c412fb097b9(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v22);
	v24 = fla((fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	i3d45c4a6f9b2e87e(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 144), [(v29 as u64); 8], &v2, 80);
	v32 = fla((fp as u64).wrapping_add(7008), 144);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	stj_u32(v2, splat(v34 as u32), |j| (((fp as u64).wrapping_add(7008)).wrapping_add(j as u64 * 144)) as *mut u8);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			stj_u32(v2, splat(v113 as u32), |j| (((fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(j as u64 * 144)) as *mut u8);
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v45 = fla((fp as u64).wrapping_add(7016), 144);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		stj_u32(v2, splat(v47 as u32), |j| (((fp as u64).wrapping_add(7016)).wrapping_add(j as u64 * 144)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((fp as u64).wrapping_add(19456), 104);
		cpy(at((fp as u64).wrapping_add(19456), iota(0), 104), at((fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = { let c0: R<2> = splat(v50 as u32); i49d9ca6d9a867fc4(cx, fp.wrapping_add(23552), v2[0], v2[1], v23, c0[0], c0[1], v56, v55[0], v55[1], v55[2], v55[3]) };
		stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((fp as u64).wrapping_add(7048)).wrapping_add(j as u64 * 144)) as *mut u8);
		v60 = fla((fp as u64).wrapping_add(7020), 144);
		v61 = fla((fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		stj_u32(v2, sub_r(v62, v64), |j| (((fp as u64).wrapping_add(7020)).wrapping_add(j as u64 * 144)) as *mut u8);
		v67 = fla((fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((fp as u64).wrapping_add(7024)).wrapping_add(j as u64 * 144)) as *mut u8);
		v73 = fla((fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((fp as u64).wrapping_add(7028)).wrapping_add(j as u64 * 144)) as *mut u8);
		v79 = fla((fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((fp as u64).wrapping_add(7032)).wrapping_add(j as u64 * 144)) as *mut u8);
		v83 = fla((fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((fp as u64).wrapping_add(7036)).wrapping_add(j as u64 * 144)) as *mut u8);
		v92 = fla((fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((fp as u64).wrapping_add(7040)).wrapping_add(j as u64 * 144)) as *mut u8);
		v98 = fla((fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((fp as u64).wrapping_add(7044)).wrapping_add(j as u64 * 144)) as *mut u8);
		v102 = fla((fp as u64).wrapping_add(14336), 144);
		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `killed_above`, called.
pub(super) unsafe extern "C" fn i41bedfb5fa590ff4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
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
		v12 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
		v13 = i12f33bf695dd1683(cx, fp.wrapping_add(2048), v2[0], v2[1], v12[0], v12[1], v12[2], v12[3], a3[0], a3[1]);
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
							v44 = { let c0: R<4> = splat64(a0.wrapping_add((((v25 as u64)).wrapping_mul(80u64))) as u64); iaa62e48f12ac55e1(cx, fp.wrapping_add(2048), v37[0], v37[1], c0[0], c0[1], c0[2], c0[3], v12[0], v12[1], v12[2], v12[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]) };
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

/// `clif_rows_width`, called.
pub(super) unsafe extern "C" fn i41c10e635762a804(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v22: u32;
	v2 = k;
	v8 = a1.wrapping_add(24u32);
	v11 = (((a0.wrapping_add(((v8 as u64))) as u64)) as *const u32).read_unaligned();
	v13 = (((v11 as i32)) as u32);
	v15 = (v8 & ((18446744073709551608u64 as u32)));
	v17 = v15.wrapping_add(v13.wrapping_mul(8u32));
	v22 = (((a0.wrapping_add(((v17.wrapping_add(a2.wrapping_mul(776u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v22;
}

/// `k0_pass_docs_items`'s chunk of every lane.
pub(super) unsafe fn i41c4ade74fb8482b(cx: Cx) {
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
	iaa40d920b421c8b3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_passes_more`, called.
pub(super) unsafe extern "C" fn i420c5f0de533f3b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v42: bool;
	let mut v34: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v40: bool;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14080);
		i7da6701b559a7de3(cx, fp.wrapping_add(25600), v3[0], v3[1], a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(45056);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v17 = (((v12.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v3[0], v3[1], a0, v19);
		v21 = (fp as u64).wrapping_add(22784);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(25600), v3[0], v3[1], v20, v17);
		v23 = (fp as u64).wrapping_add(28672);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v3[0], v3[1], a0, v27);
		v29 = v26.wrapping_add(12u64);
		v30 = (((v29 as u64)) as *const u32).read_unaligned();
		if ((v30 >= v17)) {
			v42 = false;
			break 'b3;
		} else {
			v34 = 16u32.wrapping_mul(v30);
			(((v29 as u64)) as *mut u32).write_unaligned(v34);
			v36 = v26.wrapping_add(16u64);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			(((v36 as u64)) as *mut u32).write_unaligned(((v37 ^ 1u32)));
			v40 = (v34 < v17);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `consolidate_encplan_items`'s chunk of every lane.
pub(super) unsafe fn i421c097626079516(cx: Cx) {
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
	i099db742c1c88238(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_run_walk`, called.
pub(super) unsafe extern "C" fn i425018892abae059(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: bool, a5: u64, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v36: i32;
	let mut v37: bool;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v70: R<2>;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: bool;
	let mut v81: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v149: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v151: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v136: u32;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v214: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v237: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v227: u32;
	let mut v251: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v269: u64;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v328: R<2>;
	let mut v331: R<2>;
	let mut v295: R<4>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	'b3: {
		v4 = k;
		v14 = 0u32;
		v36 = 0i32;
		v37 = false;
		v39 = (((a0.wrapping_add(208u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v45 = (((a0.wrapping_add(240u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v39.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 0u32)) {
			v70 = a7;
			break 'b3;
		} else {
			v51 = a0.wrapping_add(200u64);
			v52 = (fp as u64).wrapping_add(18944);
			core::ptr::copy((v51 as u64) as *const u8, (v52 as u64) as *mut u8, 48);
			v54 = (((v52 as u64)) as *const u64).read_unaligned();
			v55 = (fp as u64).wrapping_add(18968);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v57 = add_r(splat(v56 as u32), a3);
			v61 = ldg_u32_o((0u64.wrapping_add((v54 as u64))) as *const u8, ix_on(v4, v57), 4);
			v62 = i5d43ccd5fd22b4ad(cx, fp.wrapping_add(21504), v4[0], v4[1], a0, v61[0], v61[1]);
			v63 = i05fd3a13d5ceaad4(cx, fp.wrapping_add(13312), v4[0], v4[1], v43, a2[0], a2[1]);
			v65 = 328u32.wrapping_add(4u32.wrapping_mul(v47));
			v68 = (((v41.wrapping_add(((v65 as u64))) as u64)) as *const u32).read_unaligned();
			(v72, v73, v74, v75, v76, v77, v78) = (v4, 0u32, splat(4294967295u32 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
			'l4: loop {
				'b9: {
					v79 = any(&v72);
					if v79 {
						'b10: {
							v88 = (v73 < v68);
							if v88 {
								v92 = bsl_r(v72, ceq_r(v74, splat(4294967295u32 as u32)), splat(if v88 { u32::MAX } else { 0 }));
								v95 = v92;
								break 'b10;
							} else {
								v95 = splat(if v88 { u32::MAX } else { 0 });
								break 'b10;
							}
						}
						v96 = v95;
						v97 = and_r(v72, v96);
						v98 = any(&v97);
						if v98 {
							'b20: {
								v100 = bsl_r(v97, splat(v65 as u32), v75);
								v101 = add_r(v100, splat(4u32 as u32));
								v102 = 5u32.wrapping_mul(v73);
								v104 = 4u32.wrapping_mul(v102.wrapping_add(0u32));
								v105 = add_r(v101, splat(v104 as u32));
								v108 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v97, v105), 1);
								v109 = bsl_r(v97, v108, v76);
								v110 = ceq_r(v109, a3);
								v111 = v110;
								v112 = and_r(v97, v111);
								v113 = any(&v112);
								if v113 {
									v116 = bsl_r(v112, splat(v65 as u32), v77);
									v117 = add_r(v116, splat(4u32 as u32));
									v119 = 4u32.wrapping_mul(v102.wrapping_add(1u32));
									v120 = add_r(v117, splat(v119 as u32));
									v123 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v112, v120), 1);
									v124 = bsl_r(v112, v123, v78);
									v126 = bsl_r(v112, ceq_r(v124, v63), v110);
									(v129, v130, v131) = (v126, v116, v124);
									break 'b20;
								} else {
									(v129, v130, v131) = (v110, v77, v78);
									break 'b20;
								}
							}
							v132 = v129;
							v133 = and_r(v97, v132);
							v134 = bsl_r(v133, splat(v73 as u32), v74);
							if v98 {
								v136 = v73.wrapping_add(1u32);
								(v72, v73, v74, v75, v76, v77, v78) = (v97, v136, v134, v100, v109, v130, v131);
								continue 'l4;
							} else {
								v81 = v134;
								break 'b9;
							}
						} else {
							v81 = v74;
							break 'b9;
						}
					} else {
						v81 = v74;
						break 'b9;
					}
				}
				v83 = ceq_r(v81, splat(4294967295u32 as u32));
				v84 = and_r(v4, v83);
				v85 = bic_r(v4, v84);
				v86 = any(&v85);
				if v86 {
					v141 = eor_r(splat(2654435769u32 as u32), orr_r(a3, R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v144, v145, v146, v147, v148) = (v85, 0u32, splat(v14 as u32), v141, splat(v14 as u32));
					'l15: loop {
						'b23: {
							v149 = any(&v144);
							if v149 {
								v185 = add_r(a2, splat(8u32 as u32));
								v188 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v144, v185), 1);
								v189 = bsl_r(v144, v188, v146);
								v191 = clt_r(splat(v145 as u32), v189);
								v192 = and_r(v144, v191);
								v193 = any(&v192);
								if v193 {
									'b29: {
										v199 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((v145 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v200 = and_r(v192, v199);
										v201 = any(&v200);
										if v201 {
											v208 = bsl_r(v200, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v145))) as u32)), v148);
											v209 = ie9ec4e20e9c601db(cx, fp.wrapping_add(13312), v200[0], v200[1], a0, a1[0], a1[1], v208[0], v208[1]);
											v210 = v209;
											v214 = bsl_r(v200, mul_r(eor_r(v147, (lo::<2, 4>(v210))), splat(2246822519u32 as u32)), v147);
											v219 = bsl_r(v200, mul_r(eor_r(v214, (lo::<2, 4>(shr64(v210, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v147);
											(v222, v223) = (v219, v208);
											break 'b29;
										} else {
											(v222, v223) = (v147, v148);
											break 'b29;
										}
									}
									v224 = bic_r(v192, v84);
									v225 = any(&v224);
									if v225 {
										v227 = v145.wrapping_add(1u32);
										(v144, v145, v146, v147, v148) = (v224, v227, v189, v222, v223);
										continue 'l15;
									} else {
										v151 = v222;
										break 'b23;
									}
								} else {
									v151 = v147;
									break 'b23;
								}
							} else {
								v151 = v147;
								break 'b23;
							}
						}
						v153 = eor_r(v151, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v155 = lda_u32(add64(v62, splat64(344u64 as u64)), v85);
						v156 = sub_r(v155, splat(1u32 as u32));
						v157 = v65.wrapping_add(4u32);
						v158 = mul_r(splat(5u32 as u32), v81);
						v161 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(4u32 as u32))));
						v164 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v161), 1);
						v167 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(3u32 as u32))));
						v170 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v167), 1);
						v173 = add_r(splat(v157 as u32), mul_r(splat(4u32 as u32), add_r(v158, splat(2u32 as u32))));
						v176 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v173), 1);
						v180 = add_r(v170, mul_r(splat(4u32 as u32), and_r(v153, sub_r(v176, splat(1u32 as u32)))));
						v183 = ldg_u32_o((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v85, v180), 1);
						(v230, v231, v232, v233, v234, v235, v236) = (v85, v183, splat(v36 as u32), v84, splat(if v37 { u32::MAX } else { 0 }), a7, a7);
						'l28: loop {
							'b36: {
								v237 = any(&v230);
								if v237 {
									v246 = cne_r(v231, splat(0u32 as u32));
									v247 = and_r(v230, v246);
									v248 = any(&v247);
									if v248 {
										'b41: {
											v251 = sub_r(v231, splat(1u32 as u32));
											v253 = lda_u64(add64(v62, splat64(600u64 as u64)), v247);
											v254 = mul_r(splat(4u32 as u32), v251);
											v259 = lda_u32(add64(v62, add64(v253, cat_w(v254, R([vdupq_n_u32(0); 2])))), v247);
											v260 = bsl_r(v247, v259, v232);
											v262 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v260.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v263 = and_r(v247, v262);
											v264 = bic_r(v247, v263);
											v265 = bic_r(v264, v233);
											v266 = any(&v265);
											if v266 {
												'b42: {
													v269 = (fp as u64).wrapping_add(13312);
													core::ptr::copy((v51 as u64) as *const u8, (v269 as u64) as *mut u8, 48);
													v271 = (fp as u64).wrapping_add(13356);
													v272 = (((v271 as u64)) as *const u32).read_unaligned();
													v273 = (v272 == 4u32);
													if v273 {
														v283 = (fp as u64).wrapping_add(13348);
														v284 = (((v283 as u64)) as *const u32).read_unaligned();
														v286 = bsl_r(v265, splat(if ((v284 == 1u32)) { u32::MAX } else { 0 }), splat(if v273 { u32::MAX } else { 0 }));
														v289 = v286;
														break 'b42;
													} else {
														v289 = splat(if v273 { u32::MAX } else { 0 });
														break 'b42;
													}
												}
												'b47: {
													v290 = bsl_r(v265, v289, v234);
													v291 = v290;
													v292 = and_r(v265, v291);
													v293 = any(&v292);
													if v293 {
														v295 = i6df3337434839141(cx, fp.wrapping_add(13312), v292[0], v292[1], v62[0], v62[1], v62[2], v62[3], v251[0], v251[1], v156[0], v156[1]);
														v298 = bsl_r(v292, ge64s(v295, splat64(((v45 as i64)) as u64)), v290);
														v301 = v298;
														break 'b47;
													} else {
														v301 = v290;
														break 'b47;
													}
												}
												v302 = v301;
												v303 = and_r(v265, v302);
												v304 = orr_r(v263, v303);
												v305 = bic_r(v265, v304);
												v306 = bic_r(v305, v233);
												v307 = any(&v306);
												if v307 {
													v309 = { let c0: R<4> = splat64(a0 as u64); i37c26f62b4d3ebed(cx, fp.wrapping_add(13312), v306[0], v306[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v62[0], v62[1], v62[2], v62[3], v251[0], v251[1]) };
													v311 = ceq_r(v309, R([vdupq_n_u32(0); 2]));
													v312 = and_r(v306, v311);
													v313 = orr_r(v304, v312);
													v314 = bic_r(v306, v313);
													v315 = bic_r(v314, v233);
													v316 = any(&v315);
													if v316 {
														v320 = { let c0: R<2> = orr_r(v251, splat(2147483648u32 as u32)); let c1: R<2> = splat((1i64 as i32) as u32); i92f8ab67eadc60e8(cx, fp.wrapping_add(13312), v315[0], v315[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], c1[0], c1[1], a5, a6, v235[0], v235[1]) };
														v321 = bsl_r(v315, v320, v235);
														if a4 {
															v324 = bsl_r(v315, v320, v236);
															v325 = orr_r(v233, v315);
															(v276, v277, v278, v279) = (v325, v290, v321, v324);
															break 'b41;
														} else {
															(v276, v277, v278, v279) = (v233, v290, v321, v236);
															break 'b41;
														}
													} else {
														(v276, v277, v278, v279) = (v233, v290, v235, v236);
														break 'b41;
													}
												} else {
													(v276, v277, v278, v279) = (v233, v290, v235, v236);
													break 'b41;
												}
											} else {
												(v276, v277, v278, v279) = (v233, v234, v235, v236);
												break 'b41;
											}
										}
										v280 = bic_r(v247, v276);
										v281 = any(&v280);
										if v281 {
											v328 = add_r(v164, v254);
											v331 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v280, v328), 1);
											(v230, v231, v232, v233, v234, v235, v236) = (v280, v331, v260, v276, v277, v278, v279);
											continue 'l28;
										} else {
											(v239, v240, v241) = (v276, v278, v279);
											break 'b36;
										}
									} else {
										(v239, v240, v241) = (v233, v235, v236);
										break 'b36;
									}
								} else {
									(v239, v240, v241) = (v233, v235, v236);
									break 'b36;
								}
							}
							v242 = bic_r(v85, v239);
							v243 = bsl_r(v242, v240, v241);
							v70 = v243;
							break 'b3;
						}
					}
				} else {
					v70 = a7;
					break 'b3;
				}
			}
		}
	}
	return v70;
}

/// `consolidate_xpasses_again_inner`, called.
pub(super) unsafe extern "C" fn i4268262796e22800(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<2>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v132: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v150: R<2>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v5[0], v5[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words2(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = i6af855b2f4c6cdfa(cx, fp.wrapping_add(20480), v65[0], v65[1], v51, v123, v126, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words2(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = ie9fb51502d8544bc(cx, fp.wrapping_add(20480), v65[0], v65[1], v51, v123, v126, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words2(v152)[first(&v65) & 7] as u32);
											ib3e0811abc375680(cx, fp.wrapping_add(20480), v65[0], v65[1], v76, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							ib3e0811abc375680(cx, fp.wrapping_add(20480), v65[0], v65[1], v76, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v85[0], v85[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f17_group`, called.
pub(super) unsafe extern "C" fn i427126a955b2d47f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let k = R([k_0, k_1]);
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

/// `enc_forms`, called.
pub(super) unsafe extern "C" fn i428ce0a662a5c825(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v43: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v15 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v23 = clt_r(a2, splat(v15 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			if ((v17 != 1u32)) {
				(v30, v31) = (v24, splat(1u32 as u32));
				break 'b5;
			} else {
				v36 = iafdc353d4d691de0(cx, fp.wrapping_add(4608), v24[0], v24[1], a1, v15, a2[0], a2[1]);
				v38 = cne_r(v36, splat(0u32 as u32));
				v39 = bic_r(v24, v38);
				v40 = bsl_r(v39, splat(3u32 as u32), splat(6u32 as u32));
				(v30, v31) = (v24, v40);
				break 'b5;
			}
		} else {
			(v30, v31) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v32 = bic_r(v0, v30);
		v33 = any(&v32);
		if v33 {
			v43 = cge_r(a2, splat(v15.wrapping_add(v19) as u32));
			v48 = and_r(v43, cge_r(sub_r(sub_r(a2, splat(v15 as u32)), splat(v19 as u32)), splat(v21 as u32)));
			v49 = and_r(v32, v48);
			v50 = bsl_r(v49, splat(0u32 as u32), v31);
			v51 = orr_r(v30, v49);
			v52 = bic_r(v32, v51);
			v53 = bsl_r(v52, splat(1u32 as u32), v50);
			v56 = v53;
			break 'b8;
		} else {
			v56 = v31;
			break 'b8;
		}
	}
	return v56;
}

/// `ic_data`, called.
#[inline]
pub(super) unsafe extern "C" fn i42c062d588453db8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `runs_claim`, called.
pub(super) unsafe extern "C" fn i4302870f757a2200(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v21: u32;
	let mut v23: R<2>;
	'b5: {
		v3 = k;
		v8 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v10 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v11 = (words2(v10)[first(&v3) & 7] as u32);
		v12 = v11.wrapping_add(a1);
		if ((v12 > v8)) {
			'b6: {
				v15 = a0.wrapping_add(340u64);
				if ((v11 > v8)) {
					v21 = v11;
					break 'b6;
				} else {
					v21 = v8;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let x = (v12.wrapping_sub(v21) as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			v25 = 4294967295u32;
			break 'b5;
		} else {
			v25 = v11;
			break 'b5;
		}
	}
	return v25;
}

/// `part_of`, called.
pub(super) unsafe extern "C" fn i432148b7fa26de5d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v27: R<4>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	'b3: {
		v2 = k;
		v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v27 = splat64((0i64 as i64) as u64);
			break 'b3;
		} else {
			v21 = add_r(splat(v14 as u32), mul_r(splat(4u32 as u32), a2));
			v24 = ldg_u32_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = i1fe44ec770163ef1(cx, fp.wrapping_add(9728), v2[0], v2[1], a0, v24[0], v24[1], v16);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `sk_clear_form`, called.
pub(super) unsafe extern "C" fn i43705724450354a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32) {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<2>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words2(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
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
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let i = words2(v57); stj_u32(v62, splat(0u32 as u32), |j| ((0u64.wrapping_add((v66 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
						continue 'l14;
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

/// `consolidate_places`'s chunk of every lane.
pub(super) unsafe fn i438a8e50c0f7d1de(cx: Cx) {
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
	i6f767990e7e7eba2(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `consolidate_encruns_inner`, called.
pub(super) unsafe extern "C" fn i43913650ee38948a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v5: R<2>;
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
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	let mut v133: u64;
	let mut v135: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(56320), v5[0], v5[1]);
	v51 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(56320), v5[0], v5[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56320), v5[0], v5[1], v54);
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
				v100 = (fp as u64).wrapping_add(19968);
				v101 = (fp as u64).wrapping_add(26624);
				i7da6701b559a7de3(cx, fp.wrapping_add(56320), v97[0], v97[1], v48, v62, v65, true);
				v103 = (fp as u64).wrapping_add(75776);
				core::ptr::copy((v103 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				core::ptr::copy((v103 as u64) as *const u8, (v100 as u64) as *mut u8, 208);
				v107 = (((v101.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v108 = (fp as u64).wrapping_add(33280);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v97[0], v97[1], v48, v110);
				v112 = (fp as u64).wrapping_add(35328);
				i9bfe04c43c9cc5c3(cx, fp.wrapping_add(56320), v97[0], v97[1], v111, v107);
				v114 = (fp as u64).wrapping_add(59392);
				core::ptr::copy((v114 as u64) as *const u8, (v108 as u64) as *mut u8, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v97[0], v97[1], v48, v117);
				v119 = (fp as u64).wrapping_add(37632);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = ie1a04c412fb097b9(cx, fp.wrapping_add(56320), v97[0], v97[1], v48, v121);
				v123 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v108 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
				v125 = (((v123 as u64)) as *const u64).read_unaligned();
				v127 = (((v125.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v128 = (fp as u64).wrapping_add(40960);
				if646ffe564e7d69c(cx, fp.wrapping_add(56320), v97[0], v97[1], v122, v100, v127);
				v130 = (fp as u64).wrapping_add(81920);
				core::ptr::copy((v130 as u64) as *const u8, (v119 as u64) as *mut u8, 104);
				v133 = (fp as u64).wrapping_add(44288);
				i402566d93651d4cf(cx, fp.wrapping_add(56320), v97[0], v97[1], v100, v108, v118, v119);
				v135 = (fp as u64).wrapping_add(87552);
				core::ptr::copy((v135 as u64) as *const u8, (v133 as u64) as *mut u8, 352);
				i813fe213c81cc945(cx, fp.wrapping_add(56320), v97[0], v97[1], v133, v88[0], v88[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

