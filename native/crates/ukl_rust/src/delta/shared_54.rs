//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `text_ascii`, called.
pub(super) unsafe extern "C" fn ib3041a21e8ca5c03(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v23: u8;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20) = (a1, v5, v9);
			'l6: loop {
				'b10: {
					v23 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v23 as u32)) >= 128u32)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, 4294967295u32);
						break 'b10;
					} else {
						(v37, v38) = (v19, v20);
						break 'b10;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = v18.wrapping_add(1u32);
					if v40 {
						if ((v42 < v15)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l6;
						} else {
							(v27, v28) = (v37, v38);
							break 'b7;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b7;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b7;
				}
			}
		} else {
			(v27, v28) = (v5, v9);
			break 'b7;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { v15 } else { v28 });
}

/// `wv_gclaim`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ib309e7935ff8ff7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9: u32, a10: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v1: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	'b5: {
		v1 = k;
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a8), splat(3u32 as u32))));
		v32 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v29), 1);
		v35 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
		v36 = and_r(v1, v35);
		v37 = bic_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v40 = (((v24 as u64)) as *const u32).read_unaligned();
				v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v40 as u32), a8), splat(0u32 as u32))));
				v47 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v37, v44), 1);
				v48 = if74594e327578f6f(cx, fp.wrapping_add(10752), v37[0], v37[1], a1, v47[0], v47[1], a9);
				v49 = iec28f27e466aad4d(cx, fp.wrapping_add(10752), v37[0], v37[1], a1, v48[0], v48[1]);
				v50 = ceq_r(v49, R([vdupq_n_u32(0); 2]));
				v51 = v50;
				v52 = bic_r(v37, v51);
				v53 = any(&v52);
				if v53 {
					v58 = i9ed2e5e5ba3b0793(cx, fp.wrapping_add(10752), v52[0], v52[1], a1, a4, a6, a8[0], a8[1], a9, a10);
					v59 = cne_r(v58, splat(4294967295u32 as u32));
					v61 = and_r(v59, cne_r(v58, splat(4294967294u32 as u32)));
					v63 = and_r(v61, cne_r(v58, splat(4294967293u32 as u32)));
					v67 = bsl_r(v52, ceq_r(and_r(v63, cne_r(v58, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2])), v50);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v50;
					break 'b6;
				}
			}
			v71 = v70;
			v72 = and_r(v37, v71);
			v73 = orr_r(v36, v72);
			v74 = bic_r(v37, v73);
			v75 = any(&v74);
			if v75 {
				v77 = { let c0: R<4> = splat64(a1 as u64); id4e381bbac43fdf3(cx, fp.wrapping_add(10752), v74[0], v74[1], c0[0], c0[1], c0[2], c0[3], a4, a6, a8[0], a8[1], a9, a10) };
				v78 = { let c0: R<4> = splat64(a0 as u64); id16117ae68611d43(cx, fp.wrapping_add(10752), v74[0], v74[1], c0[0], c0[1], c0[2], c0[3], a1, a2, a3, a4, a5, a6, a7, a8[0], a8[1], v48[0], v48[1], v77[0], v77[1], a9, a10) };
				v79 = cne_r(v78, splat(4294967295u32 as u32));
				v80 = v79;
				v81 = and_r(v74, v80);
				v85 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v78), splat(0u32 as u32))));
				v88 = ldg_u32_o(base_on(&v81, 0u64.wrapping_add((a7 as u64))), ix_on(v81, v85), 1);
				v92 = and_r(v79, ceq_r(v88, add_r(a8, splat(1u32 as u32))));
				v93 = bic_r(v74, v92);
				v95 = bsl_r(v74, bsl_r(v93, splat(4294967295u32 as u32), v78), splat(4294967295u32 as u32));
				v56 = v95;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v56 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `plan_lines_fold_inner`, called.
pub(super) unsafe extern "C" fn ib3153901050b5aea(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v8: R<2>;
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
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(27648), v8[0], v8[1]);
	v56 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(27648), v8[0], v8[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27648), v8[0], v8[1], v59);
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
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				if ((v106 != 0u64)) {
					v111 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v112 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v102[0], v102[1], v53, v111);
					{ let c0: R<4> = splat64(v112 as u64); let c1: R<2> = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v93)); i2029f87a42560706(cx, fp.wrapping_add(27648), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1]) };
					return ;
				} else {
					if v103 {
						v118 = (fp as u64).wrapping_add(19968);
						i0c0cf14251348302(cx, fp.wrapping_add(27648), v102[0], v102[1], v53, v70);
						v120 = (fp as u64).wrapping_add(43008);
						core::ptr::copy((v120 as u64) as *const u8, (v118 as u64) as *mut u8, 216);
						v123 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v124 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v102[0], v102[1], v53, v123);
						v126 = (((v67.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v127 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v102[0], v102[1], v53, v126);
						v129 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v130 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v102[0], v102[1], v53, v129);
						{ let c0: R<4> = splat64(v118 as u64); let c1: R<4> = splat64(v124 as u64); ifae9e1f9b94ae9a6(cx, fp.wrapping_add(27648), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v127, v130, v93[0], v93[1]) };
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
}

/// `ch_record_of`, called.
pub(super) unsafe extern "C" fn ib336a8272e78a90d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v56: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25) = (v0, 0u32, splat(v9 as u32), v5);
			'l3: loop {
				'b9: {
					v26 = any(&v22);
					if v26 {
						v34 = clt_r(splat(v23 as u32), a2);
						v35 = and_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							v40 = add_r(a1, splat(168u32.wrapping_mul(v23) as u32));
							v44 = lda_u32(add64(a0, cat_w(add_r(v40, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
							v48 = eq64(sx64(v44), a3);
							v49 = and_r(v35, v48);
							v50 = bsl_r(v49, v40, v24);
							v51 = orr_r(v25, v49);
							v52 = bic_r(v35, v51);
							v53 = any(&v52);
							if v53 {
								v56 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25) = (v52, v56, v50, v51);
								continue 'l3;
							} else {
								(v28, v29) = (v51, v50);
								break 'b9;
							}
						} else {
							(v28, v29) = (v25, v24);
							break 'b9;
						}
					} else {
						(v28, v29) = (v25, v24);
						break 'b9;
					}
				}
				v30 = bic_r(v0, v28);
				v31 = bsl_r(v30, splat(4294967295u32 as u32), v29);
				v20 = v31;
				break 'b4;
			}
		} else {
			v18 = ia8451f002b7d3505(cx, fp.wrapping_add(0), v0[0], v0[1], v11, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `merge_pscan_items_n`, called.
pub(super) unsafe extern "C" fn ib371a40baf8a90fc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		ia0a211cf326833a8(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, a1, a2, false);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(26112), v2[0], v2[1], v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v2[0], v2[1], a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `clif_tape_end_of`, called.
pub(super) unsafe extern "C" fn ib38853fad45b0b42(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i59de282018d9dde1(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i3b5af93274253dea(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `drop_parts_drop`'s chunk of every lane.
pub(super) unsafe fn ib3d150316f8a383c(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ic48270cb8fe1de93(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `wave_head_settle_inner`, called.
pub(super) unsafe extern "C" fn ib3d58d66c6419ed1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v18: R<2>;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v214: bool;
	let mut v227: R<2>;
	let mut v229: u32;
	let mut v231: u32;
	let mut v233: u32;
	let mut v234: u32;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v240: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<4>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v325: R<2>;
	let mut v314: bool;
	let mut v275: u32;
	let mut v279: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v356: u32;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v346: u32;
	let mut v350: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v388: u32;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v408: u64;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v426: R<4>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v433: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v447: R<4>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v453: R<2>;
	let mut v455: u32;
	let mut v459: R<2>;
	v18 = k;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (fp as u64).wrapping_add(7936);
	v73 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(28672), v18[0], v18[1]);
	v75 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	core::ptr::copy((v73 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v78 = i21caf6f2fed31640(cx, fp.wrapping_add(28672), v18[0], v18[1], a27);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v82 = i7ae4700ab417ae6a(cx, fp.wrapping_add(28672), v18[0], v18[1], v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v70) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = v97.wrapping_add(360u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = (v99 != 0u32);
			if v100 {
				v107 = v100;
				break 'b5;
			} else {
				v104 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v105 = (v104 != 0u32);
				v107 = v105;
				break 'b5;
			}
		}
		if v107 {
			return ;
		} else {
			v112 = add_r(splat(a27.wrapping_sub(v82).wrapping_mul(8u32) as u32), a28);
			v117 = (((v96.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v112, splat(v117 as u32));
			v120 = and_r(v18, v119);
			v121 = bic_r(v18, v120);
			v122 = any(&v121);
			if v122 {
				v125 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v126 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v125);
				v128 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v128);
				v131 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v131);
				v134 = (((v86.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v135 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v134);
				v137 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v138 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v137);
				v140 = (((v86.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v121[0], v121[1], v72, v140);
				v142 = v138.wrapping_add(324u64);
				v143 = (((v142 as u64)) as *const u32).read_unaligned();
				v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v112), splat(3u32 as u32))));
				v150 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v121, v147), 1);
				v152 = cne_r(v150, splat(1610612737u32 as u32));
				v153 = and_r(v121, v152);
				v154 = orr_r(v120, v153);
				v155 = bic_r(v121, v154);
				v156 = any(&v155);
				if v156 {
					'b16: {
						v159 = (((v89 as u64)) as *const u32).read_unaligned();
						v161 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v162 = (((v142 as u64)) as *const u32).read_unaligned();
						v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v112), splat(0u32 as u32))));
						v169 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v155, v166), 1);
						v170 = if74594e327578f6f(cx, fp.wrapping_add(28672), v155[0], v155[1], v126, v169[0], v169[1], v159);
						v171 = i7281e4fb563cb140(cx, fp.wrapping_add(28672), v155[0], v155[1], v126, v135, v138, v112[0], v112[1], v159);
						v172 = { let c0: R<4> = splat64(v126 as u64); id4e381bbac43fdf3(cx, fp.wrapping_add(28672), v155[0], v155[1], c0[0], c0[1], c0[2], c0[3], v135, v138, v112[0], v112[1], v159, v161) };
						v173 = (fp as u64).wrapping_add(22784);
						v174 = v86.wrapping_add(56u64);
						v175 = (((v174 as u64)) as *const u32).read_unaligned();
						v176 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v155[0], v155[1], v72, v175);
						v178 = (((v86.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v179 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v155[0], v155[1], v72, v178);
						v181 = (((v86.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v182 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v155[0], v155[1], v72, v181);
						v183 = (fp as u64).wrapping_add(24576);
						i18dec6e21a19207b(cx, fp.wrapping_add(28672), v155[0], v155[1], v86, v176, v179, 5u32, v161, 2u32, v182);
						v185 = (fp as u64).wrapping_add(32256);
						core::ptr::copy((v185 as u64) as *const u8, (v183 as u64) as *mut u8, 56);
						core::ptr::copy((v183 as u64) as *const u8, (v173 as u64) as *mut u8, 56);
						v189 = (((v183.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v190 = iec28f27e466aad4d(cx, fp.wrapping_add(28672), v155[0], v155[1], v126, v170[0], v170[1]);
						v191 = v190;
						v192 = and_r(v155, v191);
						v193 = bic_r(v155, v191);
						v194 = any(&v192);
						if v194 {
							'b17: {
								v197 = { let c0: R<4> = splat64(v72 as u64); id16117ae68611d43(cx, fp.wrapping_add(28672), v192[0], v192[1], c0[0], c0[1], c0[2], c0[3], v126, v129, v132, v135, v173, v138, v141, v112[0], v112[1], v170[0], v170[1], v172[0], v172[1], v159, v161) };
								v198 = add_r(v170, splat(8u32 as u32));
								v201 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v192, v198), 1);
								v202 = iec28f27e466aad4d(cx, fp.wrapping_add(29696), v192[0], v192[1], v126, v170[0], v170[1]);
								v203 = v202;
								v204 = bic_r(v192, v203);
								v206 = sub_r(v201, bsl_r(v204, splat(0u32 as u32), splat(1u32 as u32)));
								v207 = ia1142b67eae2be0c(cx, fp.wrapping_add(28672), v192[0], v192[1], v126, v135, v138, v112[0], v112[1], v159);
								v209 = ceq_r(v207, splat(4294967295u32 as u32));
								v210 = bic_r(v192, v209);
								v211 = any(&v210);
								if v211 {
									v219 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v207), splat(2u32 as u32))));
									v222 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v210, v219), 1);
									v223 = bsl_r(v210, v222, splat(4294967295u32 as u32));
									v226 = v223;
									break 'b17;
								} else {
									v226 = splat(4294967295u32 as u32);
									break 'b17;
								}
							}
							'b24: {
								v227 = i7a475ba0dd174cea(cx, fp.wrapping_add(28672), v192[0], v192[1], v72, v141, v197[0], v197[1], v206[0], v206[1], v226[0], v226[1]);
								v229 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v231 = 384u32.wrapping_add(16u32.wrapping_mul(v229));
								v233 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v234 = 8u32.wrapping_mul(v233);
								v236 = add_r(splat(v231 as u32), mul_r(splat(v234 as u32), v197));
								v238 = add_r(v236, mul_r(splat(8u32 as u32), v206));
								v240 = add64(splat64(v141 as u64), cat_w(v238, R([vdupq_n_u32(0); 2])));
								v242 = ceq_r(v227, splat(4294967295u32 as u32));
								v243 = bic_r(v192, v242);
								v244 = any(&v243);
								if v244 {
									v246 = i4ac9b10ce3399165(cx, fp.wrapping_add(28672), v243[0], v243[1], v72, v226[0], v226[1], v227[0], v227[1], v206[0], v206[1]);
									v247 = bsl_w(v243, v246, splat64((0i64 as i64) as u64));
									v250 = v247;
									break 'b24;
								} else {
									v250 = splat64((0i64 as i64) as u64);
									break 'b24;
								}
							}
							stg_u64_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v238, 1, v192, v250);
							v252 = mul_r(splat(4u32 as u32), v197);
							v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(1u32 as u32))));
							v258 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v192, v255), 1);
							v259 = cat_w(v258, R([vdupq_n_u32(0); 2]));
							v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v252, splat(2u32 as u32))));
							v265 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v192, v262), 1);
							v271 = eq64(orr_r(v259, shl64(cat_w(v265, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), splat64((0i64 as i64) as u64));
							v272 = and_r(v192, v271);
							v273 = any(&v272);
							if v273 {
								v275 = (((v142 as u64)) as *const u32).read_unaligned();
								v279 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v275 as u32), v112), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v279, 1, v272, splat(1879048190u32 as u32));
								break 'b16;
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v214 = any(&v193);
					if v214 {
						'b27: {
							v286 = cne_r(v171, splat(4294967295u32 as u32));
							v287 = and_r(v193, v286);
							v288 = bic_r(v193, v286);
							v289 = any(&v287);
							if v289 {
								'b30: {
									v292 = { let c0: R<4> = splat64(v72 as u64); id16117ae68611d43(cx, fp.wrapping_add(28672), v287[0], v287[1], c0[0], c0[1], c0[2], c0[3], v126, v129, v132, v135, v173, v138, v141, v112[0], v112[1], v170[0], v170[1], v172[0], v172[1], v159, v161) };
									v293 = add_r(v170, splat(8u32 as u32));
									v296 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v287, v293), 1);
									v297 = i30359796a9b91e0f(cx, fp.wrapping_add(28672), v287[0], v287[1], v72, v135, v141, v292[0], v292[1], v296[0], v296[1], v171[0], v171[1]);
									v298 = mul_r(splat(4u32 as u32), v292);
									v301 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v298, splat(1u32 as u32))));
									v304 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v287, v301), 1);
									v307 = add64(v297, sx64(v304));
									v309 = lt64s(v307, splat64((0i64 as i64) as u64));
									v310 = and_r(v287, v309);
									v311 = any(&v310);
									if v311 {
										v316 = (((v174 as u64)) as *const u32).read_unaligned();
										v317 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v310[0], v310[1], v72, v316);
										{ let a = [(v317.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v310); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										(((v98 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
										v322 = orr_r(v154, v310);
										v325 = v322;
										break 'b30;
									} else {
										v325 = v154;
										break 'b30;
									}
								}
								v326 = bic_r(v287, v325);
								v327 = any(&v326);
								if v327 {
									v331 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v298, splat(2u32 as u32))));
									v333 = add64(splat64(v141 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
									stg_u32_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v331, 1, v326, (lo::<2, 4>(v297)));
									v336 = eq64(v297, splat64((0i64 as i64) as u64));
									v337 = eq64(v307, splat64((0i64 as i64) as u64));
									v338 = and_r(v336, splat(1));
									v341 = ceq_r(v338, and_r(v337, splat(1)));
									v342 = and_r(v326, v341);
									v343 = any(&v342);
									if v343 {
										v346 = (((v142 as u64)) as *const u32).read_unaligned();
										v350 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v346 as u32), v112), splat(3u32 as u32))));
										stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v350, 1, v342, splat(1879048190u32 as u32));
										break 'b27;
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
						v314 = any(&v288);
						if v314 {
							'b39: {
								v356 = (((v142 as u64)) as *const u32).read_unaligned();
								v360 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v356 as u32), v112), splat(2u32 as u32))));
								v363 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v288, v360), 1);
								v365 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v363.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v366 = v365;
								v367 = and_r(v288, v366);
								v368 = any(&v367);
								if v368 {
									v371 = ia1142b67eae2be0c(cx, fp.wrapping_add(28672), v367[0], v367[1], v126, v135, v138, v112[0], v112[1], v159);
									v373 = bsl_r(v367, cne_r(v371, splat(4294967295u32 as u32)), v365);
									v376 = v373;
									break 'b39;
								} else {
									v376 = v365;
									break 'b39;
								}
							}
							v377 = v376;
							v378 = and_r(v288, v377);
							v379 = any(&v378);
							if v379 {
								'b46: {
									v381 = ia1142b67eae2be0c(cx, fp.wrapping_add(28672), v378[0], v378[1], v126, v135, v138, v112[0], v112[1], v159);
									v382 = and_r(v172, splat(2147483647u32 as u32));
									v383 = { let c0: R<4> = splat64(v72 as u64); id16117ae68611d43(cx, fp.wrapping_add(28672), v378[0], v378[1], c0[0], c0[1], c0[2], c0[3], v126, v129, v132, v135, v173, v138, v141, v112[0], v112[1], v170[0], v170[1], v382[0], v382[1], v159, v161) };
									v384 = cne_r(v383, splat(4294967295u32 as u32));
									v386 = add_r(splat(v161.wrapping_mul(8u32) as u32), v382);
									v388 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v391 = add_r(add_r(splat(v388 as u32), mul_r(splat(128u32 as u32), v386)), splat(8u32 as u32));
									v394 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v378, v391), 1);
									v395 = cne_r(v394, splat(0u32 as u32));
									v398 = and_r(v395, splat(if ((v189 != 0u32)) { u32::MAX } else { 0 }));
									v399 = and_r(v378, v398);
									v400 = any(&v399);
									if v400 {
										'b47: {
											v403 = { let c0: R<4> = splat64(v72 as u64); id16117ae68611d43(cx, fp.wrapping_add(28672), v399[0], v399[1], c0[0], c0[1], c0[2], c0[3], v126, v129, v132, v135, v173, v138, v141, v112[0], v112[1], v170[0], v170[1], v172[0], v172[1], v159, v161) };
											v404 = add_r(v170, splat(8u32 as u32));
											v407 = ldg_u32_o((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v399, v404), 1);
											v408 = (fp as u64).wrapping_add(28672);
											core::ptr::copy((v72 as u64) as *const u8, (v408 as u64) as *mut u8, 176);
											v410 = mul_r(splat(8u32 as u32), v381);
											v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
											v415 = add64(splat64(v135 as u64), cat_w(v413, R([vdupq_n_u32(0); 2])));
											v416 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v399, v413), 1);
											v417 = i7a475ba0dd174cea(cx, fp.wrapping_add(36352), v399[0], v399[1], v408, v141, v403[0], v403[1], v407[0], v407[1], v416[0], v416[1]);
											v421 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v403), splat(2u32 as u32))));
											v424 = ldg_u32_o((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v399, v421), 1);
											v426 = cat_w(sub_r(splat(4294967295u32 as u32), v424), R([vdupq_n_u32(0); 2]));
											v427 = ceq_r(v417, splat(4294967295u32 as u32));
											v428 = v427;
											v429 = bic_r(v399, v428);
											v430 = any(&v429);
											if v430 {
												v439 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v429, v413), 1);
												v442 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(1u32 as u32))));
												v445 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v429, v442), 1);
												v447 = { let c0: R<2> = sub_r(v445, splat(1u32 as u32)); i4ac9b10ce3399165(cx, fp.wrapping_add(28672), v429[0], v429[1], v72, v439[0], v439[1], v417[0], v417[1], c0[0], c0[1]) };
												v449 = bsl_r(v429, lt64s(v447, v426), v427);
												v452 = v449;
												break 'b47;
											} else {
												v452 = v427;
												break 'b47;
											}
										}
										v453 = bsl_r(v399, v452, splat(if false { u32::MAX } else { 0 }));
										v433 = v453;
										break 'b46;
									} else {
										v433 = splat(if false { u32::MAX } else { 0 });
										break 'b46;
									}
								}
								v435 = orr_r(v384, v433);
								v436 = and_r(v378, v435);
								v437 = any(&v436);
								if v437 {
									v455 = (((v142 as u64)) as *const u32).read_unaligned();
									v459 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v455 as u32), v112), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v459, 1, v436, splat(1879048191u32 as u32));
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
}

/// `delta_set_grid`, called.
pub(super) unsafe extern "C" fn ib3e0811abc375680(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a2: u32) {
	let k = R([k_0, k_1]);
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `intern_place`, called.
pub(super) unsafe extern "C" fn ib3fd177f7ebf67ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					ide66375f73fed603(cx, fp.wrapping_add(3072), v2[0], v2[1], a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `square_map_items`'s chunk of every lane.
pub(super) unsafe fn ib445564d8b6dbc5a(cx: Cx) {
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
	i0a7854868278d38a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_level`, called.
pub(super) unsafe extern "C" fn ib44dd8884e247133(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v72: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v307: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v244: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v251: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<4>;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v280: bool;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v303: R<4>;
	let mut v304: R<4>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v18 = 0u32;
	v30 = 0i64;
	v31 = (((a3 as u64)) as *const u64).read_unaligned();
	v33 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v34 = a4.wrapping_add(324u64);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	v39 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v35 as u32), a5), splat(0u32 as u32))));
	v42 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v39), 1);
	v44 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v42));
	v49 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v46), 1);
	v50 = add_r(v49, splat(24u32 as u32));
	v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v50), 1);
	v54 = fla((fp as u64).wrapping_add(8960), 288);
	v55 = fla((fp as u64).wrapping_add(38656), 288);
	i5f1712bafbdaa39b(cx, fp.wrapping_add(57344), v5[0], v5[1], a0, a1, a2, a4, a5[0], a5[1], a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
	v57 = fla((fp as u64).wrapping_add(76800), 288);
	cpyb((fp as u64).wrapping_add(38656), (fp as u64).wrapping_add(76800), &v5, 288);
	v59 = fla((fp as u64).wrapping_add(48128), 288);
	cpyb((fp as u64).wrapping_add(48128), (fp as u64).wrapping_add(38656), &v5, 288);
	v61 = fla((fp as u64).wrapping_add(18176), 288);
	cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(48128), &v5, 288);
	cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(18176), &v5, 288);
	(v65, v66, v67, v68, v69) = (v5, 0u32, v13, splat64(v30 as u64), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v70 = any(&v65);
			if v70 {
				v76 = clt_r(splat(v66 as u32), v53);
				v77 = and_r(v65, v76);
				v78 = any(&v77);
				if v78 {
					'b11: {
						v81 = if74594e327578f6f(cx, fp.wrapping_add(30208), v77[0], v77[1], a1, v42[0], v42[1], v66);
						v83 = add64(splat64(a1 as u64), cat_w(v81, R([vdupq_n_u32(0); 2])));
						v84 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v77, v81), 1);
						v85 = ceq_r(v84, splat(6u32 as u32));
						v88 = orr_r(v85, ceq_r(v84, splat(8u32 as u32)));
						v89 = and_r(v77, v88);
						v90 = orr_r(v67, v89);
						v91 = bic_r(v77, v90);
						v92 = any(&v91);
						if v92 {
							'b12: {
								v95 = add_r(v81, splat(24u32 as u32));
								v97 = add64(splat64(a1 as u64), cat_w(v95, R([vdupq_n_u32(0); 2])));
								v98 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v91, v95), 1);
								v99 = ceq_r(v98, splat(4294967295u32 as u32));
								v100 = v99;
								v101 = bic_r(v91, v100);
								v102 = any(&v101);
								if v102 {
									v108 = add_r(v81, splat(12u32 as u32));
									v111 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v101, v108), 1);
									v114 = bsl_r(v101, cne_r(and_r(v111, splat(255u32 as u32)), splat(255u32 as u32)), v99);
									v117 = v114;
									break 'b12;
								} else {
									v117 = v99;
									break 'b12;
								}
							}
							'b17: {
								v118 = v117;
								v119 = bic_r(v91, v118);
								v120 = any(&v119);
								if v120 {
									v122 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v81), 1);
									v124 = bsl_r(v119, ceq_r(v122, splat(7u32 as u32)), v117);
									v127 = v124;
									break 'b17;
								} else {
									v127 = v117;
									break 'b17;
								}
							}
							v128 = v127;
							v129 = and_r(v91, v128);
							v130 = bic_r(v91, v129);
							v131 = any(&v130);
							if v131 {
								'b22: {
									v133 = add_r(v81, splat(4u32 as u32));
									v136 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v133), 1);
									v137 = i05ad92b8f2721b41(cx, fp.wrapping_add(30208), v130[0], v130[1], a2, v136[0], v136[1]);
									v138 = ceq_r(v137, splat(4294967295u32 as u32));
									v139 = v138;
									v140 = bic_r(v130, v139);
									v141 = any(&v140);
									if v141 {
										v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(4u32 as u32))));
										v150 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v140, v147), 1);
										v152 = bsl_r(v140, ceq_r(v150, splat(4294967295u32 as u32)), v138);
										v155 = v152;
										break 'b22;
									} else {
										v155 = v138;
										break 'b22;
									}
								}
								'b25: {
									v156 = v155;
									v157 = bic_r(v130, v156);
									v158 = any(&v157);
									if v158 {
										v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(4u32 as u32))));
										v166 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v157, v163), 1);
										v168 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v171 = add_r(add_r(splat(v168 as u32), mul_r(splat(128u32 as u32), v166)), splat(8u32 as u32));
										v174 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v157, v171), 1);
										v177 = bsl_r(v157, ceq_r(cne_r(v174, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v155);
										v180 = v177;
										break 'b25;
									} else {
										v180 = v155;
										break 'b25;
									}
								}
								v181 = v180;
								v182 = and_r(v130, v181);
								v183 = orr_r(v129, v182);
								v184 = bic_r(v130, v90);
								v185 = bic_r(v184, v183);
								v186 = any(&v185);
								if v186 {
									'b30: {
										v188 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v185, v95), 1);
										v189 = add_r(splat(4u32 as u32), v188);
										v190 = (((v34 as u64)) as *const u32).read_unaligned();
										v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v190 as u32), a5), v189)));
										v197 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v185, v194), 1);
										v198 = add_r(v81, splat(12u32 as u32));
										v200 = add64(splat64(a1 as u64), cat_w(v198, R([vdupq_n_u32(0); 2])));
										v201 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v185, v198), 1);
										v205 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v201.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
										v206 = and_r(v185, v205);
										v207 = bic_r(v185, v205);
										v208 = any(&v206);
										if v208 {
											v211 = i52b53da9651b2c37(cx, fp.wrapping_add(30208), v206[0], v206[1], a2, a3, v137[0], v137[1]);
											v214 = v211;
											break 'b30;
										} else {
											v214 = splat(v18 as u32);
											break 'b30;
										}
									}
									'b33: {
										v215 = bsl_r(v207, splat(4294967295u32 as u32), v214);
										v216 = ceq_r(v215, splat(4294967295u32 as u32));
										v219 = and_r(v216, cne_r(and_r(v197, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v220 = v219;
										v221 = and_r(v185, v220);
										v222 = any(&v221);
										if v222 {
											v224 = i49ccc863f02140de(cx, fp.wrapping_add(30208), v221[0], v221[1], a2, a3, v137[0], v137[1]);
											v226 = bsl_r(v221, cne_r(v224, splat(4294967295u32 as u32)), v219);
											v229 = v226;
											break 'b33;
										} else {
											v229 = v219;
											break 'b33;
										}
									}
									'b36: {
										v230 = v229;
										v231 = and_r(v185, v230);
										v232 = bic_r(v185, v230);
										v233 = any(&v231);
										if v233 {
											v235 = i49ccc863f02140de(cx, fp.wrapping_add(30208), v231[0], v231[1], a2, a3, v137[0], v137[1]);
											v236 = i49ccc863f02140de(cx, fp.wrapping_add(30208), v231[0], v231[1], a2, a3, v137[0], v137[1]);
											v237 = add_r(splat(v33 as u32), v236);
											v241 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v231, v237), 4);
											v242 = i6da35f13e2c95b6a(cx, fp.wrapping_add(38400), v231[0], v231[1], a0, v241[0], v241[1]);
											v244 = lda_u32(add64(v242, splat64(344u64 as u64)), v231);
											v246 = { let c0: R<2> = sub_r(v244, splat(1u32 as u32)); i9e3789890bd118a0(cx, fp.wrapping_add(30208), v231[0], v231[1], a0, a3, v235[0], v235[1], v197[0], v197[1], c0[0], c0[1]) };
											v247 = bsl_w(v231, v246, v68);
											v250 = v247;
											break 'b36;
										} else {
											v250 = v68;
											break 'b36;
										}
									}
									'b41: {
										v251 = any(&v232);
										if v251 {
											'b42: {
												v254 = cne_r(v215, splat(4294967295u32 as u32));
												v255 = and_r(v232, v254);
												v256 = bic_r(v232, v254);
												v257 = any(&v255);
												if v257 {
													v266 = add_r(splat(v33 as u32), v215);
													v270 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v255, v266), 4);
													v271 = i6da35f13e2c95b6a(cx, fp.wrapping_add(38400), v255[0], v255[1], a0, v270[0], v270[1]);
													v273 = lda_u32(add64(v271, splat64(344u64 as u64)), v255);
													v275 = { let c0: R<2> = sub_r(v273, splat(1u32 as u32)); i6df3337434839141(cx, fp.wrapping_add(30208), v255[0], v255[1], v271[0], v271[1], v271[2], v271[3], v197[0], v197[1], c0[0], c0[1]) };
													v276 = bsl_w(v255, v275, v250);
													v279 = v276;
													break 'b42;
												} else {
													v279 = v250;
													break 'b42;
												}
											}
											v280 = any(&v256);
											if v280 {
												v282 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v256, v198), 1);
												v284 = and_r(R(core::array::from_fn(|r| vshlq_u32(v282.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
												v285 = (((v34 as u64)) as *const u32).read_unaligned();
												v289 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v285 as u32), a5), splat(2u32 as u32))));
												v292 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v256, v289), 1);
												v294 = ieb861b6f2c3b5e26(cx, fp.wrapping_add(30208), v256[0], v256[1], v54[0], v54[1], v54[2], v54[3], v137[0], v137[1], v284[0], v284[1], v292[0], v292[1]);
												v298 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(1u32 as u32))));
												v301 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v256, v298), 1);
												v303 = { let c0: R<2> = sub_r(v301, splat(1u32 as u32)); i4ac9b10ce3399165(cx, fp.wrapping_add(30208), v256[0], v256[1], a0, v294[0], v294[1], v197[0], v197[1], c0[0], c0[1]) };
												v304 = bsl_w(v256, v303, v279);
												v260 = v304;
												break 'b41;
											} else {
												v260 = v279;
												break 'b41;
											}
										} else {
											v260 = v250;
											break 'b41;
										}
									}
									v262 = lt64s(v69, v260);
									v263 = and_r(v185, v262);
									v264 = bsl_w(v263, v260, v69);
									(v105, v106) = (v260, v264);
									break 'b11;
								} else {
									(v105, v106) = (v68, v69);
									break 'b11;
								}
							} else {
								(v105, v106) = (v68, v69);
								break 'b11;
							}
						} else {
							(v105, v106) = (v68, v69);
							break 'b11;
						}
					}
					if v92 {
						v307 = v66.wrapping_add(1u32);
						(v65, v66, v67, v68, v69) = (v91, v307, v90, v105, v106);
						continue 'l1;
					} else {
						v72 = v106;
						break 'b6;
					}
				} else {
					v72 = v69;
					break 'b6;
				}
			} else {
				v72 = v69;
				break 'b6;
			}
		}
		return add64(v72, splat64((1i64 as i64) as u64));
	}
}

/// `merge_ranks_items`'s chunk of every lane.
pub(super) unsafe fn ib4542e949b7bf655(cx: Cx) {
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
	i39bbc7ace535c622(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `claim`, called.
pub(super) unsafe extern "C" fn ib470aa57809f3971(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = { let c0: R<4> = add64(v26, splat64(((a2 as u64)) as u64)); idb7e7f4cebd769e7(cx, fp.wrapping_add(2560), v17[0], v17[1], a0, a1, c0[0], c0[1], c0[2], c0[3]) };
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `fx_checked_here`, called.
pub(super) unsafe extern "C" fn ib471c9f6f0ca6f3f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v3: R<2>;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	'b5: {
		v0 = k;
		v3 = R([vdupq_n_u32(0); 2]);
		v13 = false;
		v16 = (l64(a0)[first(&v0) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(8u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32_o(add64(v23, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v31 = add64(a0, splat64(52u64 as u64));
				v32 = lda_u32(v31, v0);
				v33 = ceq_r(v32, splat(4u32 as u32));
				v34 = v33;
				v35 = and_r(v0, v34);
				v37 = lda_u32(add64(a0, splat64(44u64 as u64)), v35);
				v40 = and_r(v33, ceq_r(v37, splat(1u32 as u32)));
				v41 = and_r(v0, v40);
				v42 = any(&v41);
				if v42 {
					v48 = ceq_r(v30, splat(1u32 as u32));
					v49 = v48;
					v50 = and_r(v41, v49);
					v51 = lda_u64(v22, v50);
					v57 = lda_u32_o(add64(v51, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v50);
					v59 = lda_u32(add64(a0, splat64(48u64 as u64)), v50);
					v61 = and_r(v48, ceq_r(v57, v59));
					(v64, v65) = (v41, v61);
					break 'b6;
				} else {
					(v64, v65) = (v3, splat(if v13 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v66 = bic_r(v0, v64);
			v67 = lda_u32(v31, v66);
			v69 = ceq_r(v67, splat(4u32 as u32));
			v70 = and_r(v66, v69);
			v72 = bsl_r(v70, ceq_r(v30, splat(3u32 as u32)), v65);
			v73 = orr_r(v64, v70);
			v74 = bic_r(v66, v73);
			v76 = bsl_r(v74, ceq_r(v30, splat(0u32 as u32)), v72);
			v46 = v76;
			break 'b5;
		} else {
			v44 = i64a683c0bfef4bdd(cx, fp.wrapping_add(0), v0[0], v0[1], v16, a1[0], a1[1]);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `wave_filter_count`'s chunk of every lane.
pub(super) unsafe fn ib4b57fa8c275914d(cx: Cx) {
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
	i820e574564bb0bbe(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_port`, called.
pub(super) unsafe extern "C" fn ib4c8d429e502e496(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = i24d5431cac951a6a(cx, fp.wrapping_add(2560), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4, a5);
		v16 = add64(a2, splat64(324u64 as u64));
		v17 = lda_u32(v16, v1);
		v24 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v17, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i93cd8ef9a720edb7(cx, fp.wrapping_add(2560), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = and_r(v1, v37);
		v39 = any(&v38);
		if v39 {
			v41 = lda_u32(v16, v38);
			v48 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v38);
			v49 = { let c0: R<2> = splat(a4 as u32); i9d3c8b40de9f304e(cx, fp.wrapping_add(2560), v38[0], v38[1], a0[0], a0[1], a0[2], a0[3], v48[0], v48[1], c0[0], c0[1]) };
			v50 = iadfebb842b00da93(cx, fp.wrapping_add(2560), v38[0], v38[1], a0[0], a0[1], a0[2], a0[3], v49[0], v49[1]);
			v52 = bsl_r(v38, ceq_r(v50, R([vdupq_n_u32(0); 2])), v36);
			v55 = v52;
			break 'b6;
		} else {
			v55 = v36;
			break 'b6;
		}
	}
	v56 = v55;
	v57 = bic_r(v1, v56);
	return orr_r(v15, bsl_r(v57, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `clif_tape_number`, called.
pub(super) unsafe extern "C" fn ib4cd7d68ce9e3d50(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i2a22f6b47aae61e9(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = idb0ec5361e439d7a(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `sk_reading`, called.
pub(super) unsafe extern "C" fn ib4dc1019bbb1771f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v8: R<2>;
	let mut v24: R<4>;
	let mut v434: u64;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v71: u32;
	let mut v79: R<4>;
	let mut v80: u32;
	let mut v103: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v197: R<4>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<4>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v212: bool;
	let mut v204: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v180: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v426: R<4>;
	let mut v431: R<2>;
	let mut v231: R<4>;
	let mut v233: R<4>;
	let mut v234: bool;
	let mut v217: R<2>;
	let mut v219: R<4>;
	let mut v277: R<2>;
	let mut v278: u64;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v283: bool;
	let mut v275: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v251: R<4>;
	let mut v254: R<4>;
	let mut v257: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v320: R<4>;
	let mut v323: R<4>;
	let mut v324: bool;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v346: R<2>;
	let mut v347: u64;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v327: u64;
	let mut v351: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v259: u64;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v368: R<4>;
	let mut v370: R<4>;
	let mut v371: bool;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v395: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v388: R<4>;
	let mut v392: u64;
	'b5: {
		v8 = k;
		v24 = fla((fp as u64).wrapping_add(1024), 4);
		v434 = (fp as u64).wrapping_add(1024);
		{ let v: R<4> = a0; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(1280), 4);
		{ let v = a1; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v28 = fla((fp as u64).wrapping_add(1408), 4);
		{ let v = a2; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v30 = fla((fp as u64).wrapping_add(1536), 4);
		{ let v = and_r(splat(if true { u32::MAX } else { 0 }), splat(1)); stj_u8(v8, v, |j| (((fp as u64).wrapping_add(1536)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v32 = ida0df3bf602f9a5a(cx, fp.wrapping_add(5632), v8[0], v8[1], v434);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = ida0df3bf602f9a5a(cx, fp.wrapping_add(5632), v37[0], v37[1], v434);
				v41 = v40;
				v42 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v37[0], v37[1], v434);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = ida0df3bf602f9a5a(cx, fp.wrapping_add(5632), v37[0], v37[1], v434);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v37[0], v37[1], v434);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<2, 4>(eor_r(v83, sub64(R([vdupq_n_u32(0); 4]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 4]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v37[0], v37[1], v434);
			v105 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 2]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(splat64(v146 as u64), v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v157[0], v157[1], v434);
										v162 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v157[0], v157[1], v434);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v180 = v146.wrapping_add(1u64);
											(v145, v146, v147, v148) = (v176, v180, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v184 = ceq_r(v41, splat(1u32 as u32));
							v185 = and_r(v126, v184);
							v186 = bic_r(v126, v184);
							v187 = any(&v185);
							if v187 {
								v197 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v185[0], v185[1], v434);
								(v206, v207, v208, v209, v210, v211) = (v185, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v212 = any(&v206);
										if v212 {
											v221 = lt64(splat64(v207 as u64), v104);
											v222 = v221;
											v223 = and_r(v206, v222);
											v224 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
											v226 = and_r(v221, v224);
											v227 = and_r(v206, v226);
											v228 = any(&v227);
											if v228 {
												'b62: {
													v231 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v227[0], v227[1], v434);
													v233 = bsl_w(v227, add64(v208, v231), v208);
													v234 = (v207 > 0u64);
													if v234 {
														v238 = bsl_r(v227, eq64(v231, splat64(0u64 as u64)), splat(if v234 { u32::MAX } else { 0 }));
														v241 = v238;
														break 'b62;
													} else {
														v241 = splat(if v234 { u32::MAX } else { 0 });
														break 'b62;
													}
												}
												'b74: {
													v244 = orr_r(v241, ge64(v233, splat64(4096u64 as u64)));
													v245 = and_r(v227, v244);
													v246 = bsl_r(v245, splat(if false { u32::MAX } else { 0 }), v209);
													v247 = orr_r(v210, v245);
													v248 = bic_r(v227, v247);
													v249 = any(&v248);
													if v249 {
														v251 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v248[0], v248[1], v434);
														v254 = bsl_w(v248, add64(v211, mul64(v251, v251)), v211);
														v257 = v254;
														break 'b74;
													} else {
														v257 = v211;
														break 'b74;
													}
												}
												if v249 {
													v259 = v207.wrapping_add(1u64);
													(v206, v207, v208, v209, v210, v211) = (v248, v259, v233, v246, v247, v257);
													continue 'l41;
												} else {
													(v214, v215, v216) = (v247, v246, v257);
													break 'b55;
												}
											} else {
												(v214, v215, v216) = (v210, v209, v211);
												break 'b55;
											}
										} else {
											(v214, v215, v216) = (v210, v209, v211);
											break 'b55;
										}
									}
									v217 = bic_r(v185, v214);
									v219 = bsl_w(v217, v104, v140);
									(v200, v201, v202, v203) = (v215, v214, v219, v216);
									break 'b42;
								}
							} else {
								(v200, v201, v202, v203) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v204 = any(&v186);
						if v204 {
							'b61: {
								v263 = ceq_r(v41, splat(2u32 as u32));
								v264 = and_r(v186, v263);
								v265 = bic_r(v186, v263);
								v266 = any(&v264);
								if v266 {
									(v277, v278, v279, v280, v281, v282) = (v264, 0u64, v200, v201, v202, v203);
									'l60: loop {
										'b71: {
											v283 = any(&v277);
											if v283 {
												v296 = lt64(splat64(v278 as u64), v104);
												v297 = v296;
												v298 = and_r(v277, v297);
												v299 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
												v301 = and_r(v296, v299);
												v302 = and_r(v277, v301);
												v303 = any(&v302);
												if v303 {
													v306 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v302[0], v302[1], v434);
													v307 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v302[0], v302[1], v434);
													v309 = ge64(v306, splat64(4294967296u64 as u64));
													v310 = and_r(v302, v309);
													v311 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), v279);
													v312 = orr_r(v280, v310);
													v313 = bic_r(v302, v312);
													v315 = lt64(splat64(0u64 as u64), v307);
													v316 = and_r(v313, v315);
													v320 = bsl_w(v316, add64(v281, splat64(1u64 as u64)), v281);
													v323 = bsl_w(v316, add64(v282, mul64(v307, v307)), v282);
													v324 = any(&v313);
													if v324 {
														v327 = v278.wrapping_add(1u64);
														(v277, v278, v279, v280, v281, v282) = (v313, v327, v311, v312, v320, v323);
														continue 'l60;
													} else {
														(v285, v286, v287, v288) = (v312, v311, v320, v323);
														break 'b71;
													}
												} else {
													(v285, v286, v287, v288) = (v280, v279, v281, v282);
													break 'b71;
												}
											} else {
												(v285, v286, v287, v288) = (v280, v279, v281, v282);
												break 'b71;
											}
										}
										v289 = bic_r(v264, v285);
										v291 = lt64(splat64(1024u64 as u64), v104);
										v292 = and_r(v289, v291);
										v293 = bsl_r(v292, splat(if false { u32::MAX } else { 0 }), v286);
										v294 = orr_r(v285, v292);
										(v271, v272, v273, v274) = (v293, v294, v287, v288);
										break 'b61;
									}
								} else {
									(v271, v272, v273, v274) = (v200, v201, v202, v203);
									break 'b61;
								}
							}
							v275 = any(&v265);
							if v275 {
								'b78: {
									v331 = ceq_r(v41, splat(3u32 as u32));
									v332 = and_r(v265, v331);
									v333 = bic_r(v265, v331);
									v334 = any(&v332);
									if v334 {
										(v346, v347, v348, v349, v350) = (v332, 0u64, splat64(0u64 as u64), v271, v272);
										'l77: loop {
											'b85: {
												v351 = any(&v346);
												if v351 {
													v358 = lt64(splat64(v347 as u64), v104);
													v359 = v358;
													v360 = and_r(v346, v359);
													v361 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
													v363 = and_r(v358, v361);
													v364 = and_r(v346, v363);
													v365 = any(&v364);
													if v365 {
														'b90: {
															v368 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v364[0], v364[1], v434);
															v370 = bsl_w(v364, add64(v348, v368), v348);
															v371 = (v347 > 0u64);
															if v371 {
																v375 = bsl_r(v364, eq64(v368, splat64(0u64 as u64)), splat(if v371 { u32::MAX } else { 0 }));
																v378 = v375;
																break 'b90;
															} else {
																v378 = splat(if v371 { u32::MAX } else { 0 });
																break 'b90;
															}
														}
														'b93: {
															v381 = orr_r(v378, ge64(v370, splat64(8192u64 as u64)));
															v382 = and_r(v364, v381);
															v383 = bsl_r(v382, splat(if false { u32::MAX } else { 0 }), v349);
															v384 = orr_r(v350, v382);
															v385 = bic_r(v364, v384);
															v386 = any(&v385);
															if v386 {
																v388 = idef6939cf8f856ef(cx, fp.wrapping_add(5632), v385[0], v385[1], v434);
																break 'b93;
															} else {
																break 'b93;
															}
														}
														if v386 {
															v392 = v347.wrapping_add(1u64);
															(v346, v347, v348, v349, v350) = (v385, v392, v370, v383, v384);
															continue 'l77;
														} else {
															(v353, v354) = (v384, v383);
															break 'b85;
														}
													} else {
														(v353, v354) = (v350, v349);
														break 'b85;
													}
												} else {
													(v353, v354) = (v350, v349);
													break 'b85;
												}
											}
											v355 = bic_r(v332, v353);
											v356 = any(&v355);
											if v356 {
												v395 = i3ae0fdfe14cb3c73(cx, fp.wrapping_add(5632), v355[0], v355[1], v66[0], v66[1], v66[2], v66[3], v67[0], v67[1], v42[0], v42[1], v42[2], v42[3]);
												v397 = bsl_w(v355, v395, v273);
												v398 = i4ff0ee04162d288b(cx, fp.wrapping_add(5632), v355[0], v355[1], v42[0], v42[1], v42[2], v42[3], v42[0], v42[1], v42[2], v42[3]);
												v400 = lt64(v103, v42);
												v401 = bic_r(v355, v400);
												v403 = lt64(v398, v103);
												v404 = bic_r(v401, v403);
												v407 = bsl_w(v355, bsl_w(v401, bsl_w(v404, v103, v398), v42), v274);
												(v339, v340, v341, v342) = (v354, v353, v397, v407);
												break 'b78;
											} else {
												(v339, v340, v341, v342) = (v354, v353, v273, v274);
												break 'b78;
											}
										}
									} else {
										(v339, v340, v341, v342) = (v271, v272, v273, v274);
										break 'b78;
									}
								}
								v343 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v339);
								v344 = orr_r(v340, v333);
								(v190, v191, v192, v193) = (v344, v343, v341, v342);
								break 'b38;
							} else {
								(v190, v191, v192, v193) = (v272, v271, v273, v274);
								break 'b38;
							}
						} else {
							(v190, v191, v192, v193) = (v201, v200, v202, v203);
							break 'b38;
						}
					} else {
						(v190, v191, v192, v193) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v194 = bic_r(v110, v190);
				v195 = any(&v194);
				if v195 {
					v410 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 2]));
					v411 = ceq_r(v410, R([vdupq_n_u32(0); 2]));
					v412 = v411;
					v413 = bic_r(v194, v412);
					v414 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r))));
					v417 = orr_r(v411, cne_r(v414, a2));
					v418 = and_r(v194, v417);
					v419 = bsl_r(v418, splat(if false { u32::MAX } else { 0 }), v191);
					v420 = orr_r(v190, v418);
					v421 = bic_r(v194, v420);
					v422 = any(&v421);
					if v422 {
						sta_u64(a3, v421, v42);
						v426 = add64(a3, splat64(8u64 as u64));
						sta_u64(v426, v421, v192);
						sta_u64(add64(a3, splat64(16u64 as u64)), v421, v193);
						v431 = bsl_r(v421, splat(if true { u32::MAX } else { 0 }), v419);
						v45 = v431;
						break 'b5;
					} else {
						v45 = v419;
						break 'b5;
					}
				} else {
					v45 = v191;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `wv_ends_here`, called.
pub(super) unsafe extern "C" fn ib54aaa70aa288198(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = ib7895ca422e7f5ad(cx, fp.wrapping_add(1536), v1[0], v1[1], a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `ch_ctx_var`, called.
pub(super) unsafe extern "C" fn ib5e44662d7742740(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v29: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v31: R<2>;
	let mut v55: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v20 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			(v26, v27, v28) = (v0, 0u32, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v48 = clt_r(splat(v27 as u32), a2);
						v49 = and_r(v26, v48);
						v50 = any(&v49);
						if v50 {
							v55 = bsl_r(v49, and_r(v28, sub_r(v28, splat(1u32 as u32))), v28);
							if v50 {
								v58 = v27.wrapping_add(1u32);
								(v26, v27, v28) = (v49, v58, v55);
								continue 'l3;
							} else {
								v31 = v55;
								break 'b9;
							}
						} else {
							v31 = v28;
							break 'b9;
						}
					} else {
						v31 = v28;
						break 'b9;
					}
				}
				v33 = ceq_r(v31, splat(0u32 as u32));
				v34 = bic_r(v0, v33);
				v37 = R(core::array::from_fn(|r| vclzq_u32(and_r(v31, sub_r(splat(0u32 as u32), v31)).0[r])));
				v39 = bsl_r(v34, sub_r(splat(31u32 as u32), v37), splat(32u32 as u32));
				v40 = add_r(a1, splat(40u32 as u32));
				v45 = lda_u64_o(add64(a0, cat_w(add_r(v40, mul_r(splat(8u32 as u32), v39)), R([vdupq_n_u32(0); 2]))), v0);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i80edb5f71f4b690b(cx, fp.wrapping_add(0), v0[0], v0[1], v11, a1[0], a1[1], a2[0], a2[1]);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `rows_init`, called.
pub(super) unsafe extern "C" fn ib644a232e9c543f6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<4>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v28: u64;
	let mut v71: u64;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v68 = a3.wrapping_sub(v67);
		v69 = add64(v66, splat64(v68 as u64));
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
				v28 = ((v21 as u64)).wrapping_mul(4u64);
				v71 = v28.wrapping_shl(5u64 as u32);
				v29 = add64(v69, splat64(v71 as u64));
				v30 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				{ let i = words2(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
				v36 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words2(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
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
	v45 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v0, splat(a5 as u32));
	v49 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v0, splat(a4 as u32));
	{ let c0: R<2> = add_r(a1, splat(24u32 as u32)); if67aab689df0d722(cx, fp.wrapping_add(2560), v0[0], v0[1], a0, c0[0], c0[1], a2[0], a2[1], a4, 8u32) };
	return ;
}

