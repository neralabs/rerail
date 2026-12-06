//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `delta_start`, called.
pub(super) unsafe extern "C" fn id7e3f3608323407a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v23: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v6 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = 0u32;
	(v16, v17, v18, v19, v20) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v16);
			if v21 {
				v27 = cne_r(v17, splat(4294967295u32 as u32));
				v28 = and_r(v16, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = if29bf7ac1a461212(cx, fp.wrapping_add(7168), v28[0], v28[1], a0, v17[0], v17[1]);
						v34 = lda_u32(add64(v32, splat64(328u64 as u64)), v28);
						v37 = ceq_r(ceq_r(v34, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
						v38 = and_r(v28, v37);
						v39 = any(&v38);
						if v39 {
							v42 = i53756064951ef786(cx, fp.wrapping_add(7168), v38[0], v38[1], v32[0], v32[1], v32[2], v32[3]);
							v44 = bsl_r(v38, add_r(v18, v42), v19);
							v45 = orr_r(v20, v38);
							(v48, v49) = (v45, v44);
							break 'b9;
						} else {
							(v48, v49) = (v20, v19);
							break 'b9;
						}
					}
					v50 = bic_r(v28, v48);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(add64(v32, splat64(336u64 as u64)), v50);
						v56 = lda_u32(add64(v32, splat64(332u64 as u64)), v50);
						v58 = clt_r(v54, v56);
						v59 = bic_r(v50, v58);
						v62 = bsl_r(v50, add_r(v18, bsl_r(v59, v56, v54)), v18);
						v64 = lda_u32(add64(v32, splat64(64u64 as u64)), v50);
						v65 = ceq_r(v64, splat(809911634u32 as u32));
						v66 = v65;
						v67 = and_r(v50, v66);
						v69 = lda_u32(add64(v32, splat64(68u64 as u64)), v67);
						v72 = and_r(v65, cgt_r(v69, splat(0u32 as u32)));
						v73 = and_r(v50, v72);
						v74 = bic_r(v50, v72);
						v76 = lda_u32(add64(v32, splat64(72u64 as u64)), v73);
						v78 = bsl_r(v50, bsl_r(v74, splat(4294967295u32 as u32), v76), v17);
						(v16, v17, v18, v19, v20) = (v50, v78, v62, v49, v48);
						continue 'l1;
					} else {
						(v16, v17, v18, v19, v20) = (v50, v17, v18, v49, v48);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v23 = bic_r(v6, v20);
		return bsl_r(v23, v18, v19);
	}
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn id800ccd59a2b2174(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = id1a837e201567824(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ieef993e4cfce3bd6(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn id825ee3d033af780(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v8: u64;
	let mut v10: R<4>;
	v0 = k;
	v5 = i9db7bd0837086154(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	i31b3a3c2fac97994(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, v5);
	v8 = (fp as u64).wrapping_add(18432);
	core::ptr::copy((v8 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v10 = if1c4705255e2ddd4(cx, fp.wrapping_add(9728), v0[0], v0[1], v6, a2, a3);
	return v10;
}

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn id85424c7ffd1f0f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = ia7d0b24c1a14711d(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1, a2[0], a2[1]);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	icca6e903cb52d6e0(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, v5[0], v5[1]);
	v8 = fla((fp as u64).wrapping_add(18432), 80);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
	v10 = { let c0: R<2> = splat(a3 as u32); i38fd34070b408a98(cx, fp.wrapping_add(9728), v0[0], v0[1], v6[0], v6[1], v6[2], v6[3], a2[0], a2[1], c0[0], c0[1]) };
	return v10;
}

/// `po_line_of`, called.
pub(super) unsafe extern "C" fn id863dd29aba6ee8e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v95: R<4>;
	'b3: {
		v1 = k;
		v18 = 0i64;
		v19 = fla((fp as u64).wrapping_add(8192), 128);
		stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(8192)).wrapping_add(j as u64 * 128)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(8200), 128);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(8200)).wrapping_add(j as u64 * 128)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(8208), 128);
		stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(8208)).wrapping_add(j as u64 * 128)) as *mut u8);
		v25 = fla((fp as u64).wrapping_add(8216), 128);
		v28 = lda_u32_o(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
		stj_u64(v1, sx64(v28), |j| (((fp as u64).wrapping_add(8216)).wrapping_add(j as u64 * 128)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(8224), 128);
		v36 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		stj_u64(v1, sx64(v36), |j| (((fp as u64).wrapping_add(8224)).wrapping_add(j as u64 * 128)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(8240), 128);
		v44 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v46 = ceq_r(v44, splat(2u32 as u32));
		v47 = bic_r(v1, v46);
		stj_u32(v1, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8240)).wrapping_add(j as u64 * 128)) as *mut u8);
		v50 = fla((fp as u64).wrapping_add(8248), 128);
		stj_u32(v1, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((fp as u64).wrapping_add(8248)).wrapping_add(j as u64 * 128)) as *mut u8);
		v54 = fla((fp as u64).wrapping_add(8252), 128);
		stj_u32(v1, a5, |j| (((fp as u64).wrapping_add(8252)).wrapping_add(j as u64 * 128)) as *mut u8);
		v56 = fla((fp as u64).wrapping_add(8256), 128);
		v60 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v64 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v65 = add64(v19, splat64(72u64 as u64));
		v66 = ia31690a255a33190(cx, fp.wrapping_add(16384), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v60[0], v60[1], v64[0], v64[1], v65[0], v65[1], v65[2], v65[3]);
		v67 = v66;
		v68 = bic_r(v1, v67);
		stj_u32(v1, bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8256)).wrapping_add(j as u64 * 128)) as *mut u8);
		v71 = fla((fp as u64).wrapping_add(8244), 128);
		v72 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v74 = cne_r(v72, splat(0u32 as u32));
		v75 = and_r(v1, v74);
		v76 = bic_r(v1, v74);
		v77 = fla((fp as u64).wrapping_add(8312), 128);
		v78 = ld_u32(((fp as u64).wrapping_add(8312)) as *const u8, iota(0), 128);
		stj_u32(v1, bsl_r(v76, splat(0u32 as u32), v78), |j| (((fp as u64).wrapping_add(8244)).wrapping_add(j as u64 * 128)) as *mut u8);
		v81 = fla((fp as u64).wrapping_add(8232), 128);
		v82 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v84 = cne_r(v82, splat(0u32 as u32));
		v85 = and_r(v1, v84);
		v86 = bic_r(v1, v84);
		v87 = any(&v85);
		if v87 {
			v89 = i391081f260f00d8e(cx, fp.wrapping_add(16384), v85[0], v85[1], a1[0], a1[1], a1[2], a1[3], v65[0], v65[1], v65[2], v65[3]);
			v92 = v89;
			break 'b3;
		} else {
			v92 = splat64(v18 as u64);
			break 'b3;
		}
	}
	stj_u64(v1, bsl_w(v86, splat64((0i64 as i64) as u64), v92), |j| (((fp as u64).wrapping_add(8232)).wrapping_add(j as u64 * 128)) as *mut u8);
	v95 = fla((fp as u64).wrapping_add(12288), 128);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(8192), &v1, 128);
	return ;
}

/// `consolidate_encsum_inner`, called.
pub(super) unsafe extern "C" fn id882b7f1ec696106(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(56832), v5[0], v5[1]);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v5[0], v5[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v5[0], v5[1], v54);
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
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				ia8daa9736cbd5d7b(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i680594ae854a1e67(cx, fp.wrapping_add(56832), v97[0], v97[1], v111, v107[0], v107[1]);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				{ let c0: R<4> = splat64(v122 as u64); i0bbe45c827781826(cx, fp.wrapping_add(56832), v97[0], v97[1], c0[0], c0[1], c0[2], c0[3], v100[0], v100[1], v100[2], v100[3], v127[0], v127[1]) };
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				{ let c0: R<4> = splat64(v118 as u64); i513c76a836f93f2b(cx, fp.wrapping_add(56832), v97[0], v97[1], v100[0], v100[1], v100[2], v100[3], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v119[0], v119[1], v119[2], v119[3]) };
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				if400595a701bd0a7(cx, fp.wrapping_add(56832), v97[0], v97[1], v133[0], v133[1], v133[2], v133[3], v88[0], v88[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `cache_open_open_inner`, called.
pub(super) unsafe extern "C" fn id89638193b9124f1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v15: R<2>;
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
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: bool;
	let mut v128: u64;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u64;
	let mut v139: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(21504), v15[0], v15[1]);
	v61 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i21caf6f2fed31640(cx, fp.wrapping_add(21504), v15[0], v15[1], a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = i7ae4700ab417ae6a(cx, fp.wrapping_add(21504), v15[0], v15[1], v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v98 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v103 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v105 = cge_r(v98, splat(v103 as u32));
			v106 = and_r(v15, v105);
			v107 = bic_r(v15, v106);
			v108 = any(&v107);
			if v108 {
				v111 = cne_r(v98, splat(0u32 as u32));
				v112 = and_r(v107, v111);
				v113 = orr_r(v106, v112);
				v114 = bic_r(v107, v113);
				v115 = any(&v114);
				if v115 {
					'b14: {
						v119 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v120 = ifb64803d849ff25c(cx, fp.wrapping_add(21504), v114[0], v114[1], v58, v119);
						v121 = (((v75 as u64)) as *const u64).read_unaligned();
						v122 = v120.wrapping_add(336u64);
						v123 = (((v122 as u64)) as *const u64).read_unaligned();
						v124 = (v123 == 0u64);
						if v124 {
							v128 = (((v120.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v129 = (v128 == v121);
							v132 = v129;
							break 'b14;
						} else {
							v132 = v124;
							break 'b14;
						}
					}
					'b17: {
						(((v120.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v135 = v120.wrapping_add(344u64);
						if v132 {
							v139 = 1u32;
							break 'b17;
						} else {
							v139 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v135 as u64)) as *mut u64).write_unaligned(((v139 as u64)));
						if ((!v132)) {
							(((v120.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v120.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v122 as u64)) as *mut u64).write_unaligned(1u64);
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

/// `cache_hash`, called.
pub(super) unsafe extern "C" fn id8b520fa8fea28e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1: u32, a2: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<2, 4>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `clif_f16_size`, called.
pub(super) unsafe extern "C" fn id9498a8cf7c35c41(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = i724962b965c161ff(cx, fp.wrapping_add(3584), v2[0], v2[1], a0, a1, a2, 0u32, a3[0], a3[1]);
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `ix_entry`, called.
pub(super) unsafe extern "C" fn id982fe8725f92703(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v10 = lda_u32_o(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v17 = lda_u32_o(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = lo::<2, 4>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `po_estimate`, called.
pub(super) unsafe extern "C" fn id9ba5aaeb91e55a0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v3: R<2>;
	let mut v210: R<4>;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: R<4>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v40: R<4>;
	let mut v49: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v165: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v166: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v157: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v168: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v169: R<4>;
	let mut v118: bool;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v203: R<4>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v207: u32;
	let mut v146: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	'b3: {
		v3 = k;
		v210 = fla((fp as u64).wrapping_add(0), 4);
		v211 = (fp as u64).wrapping_add(0);
		v212 = a6.wrapping_sub(v211);
		v213 = add64(v210, splat64(v212 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v14 = 0u64;
		v19 = 0u32;
		v23 = i079bc9017f820734(cx, fp.wrapping_add(16384), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		{ let v = splat(3u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v212 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v212 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v26 = ceq_r(a4, splat(0u32 as u32));
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i07c44e30126233ed(cx, fp.wrapping_add(16384), v27[0], v27[1], a5[0], a5[1], a5[2], a5[3], 65536u64);
			(v33, v34) = (v27, v30);
			break 'b3;
		} else {
			(v33, v34) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v35 = bic_r(v3, v33);
		v36 = any(&v35);
		if v36 {
			(v42, v43, v44, v45, v46, v47, v48) = (v35, 0u32, splat64(v14 as u64), splat(v19 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v49 = any(&v42);
					if v49 {
						v55 = clt_r(splat(v43 as u32), v23);
						v58 = and_r(v55, splat(if ((v43 < 16u32)) { u32::MAX } else { 0 }));
						v59 = and_r(v42, v58);
						v60 = any(&v59);
						if v60 {
							'b19: {
								v66 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((v43 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v67 = and_r(v59, v66);
								v68 = bic_r(v59, v67);
								v69 = bic_r(v68, v33);
								v70 = any(&v69);
								if v70 {
									'b21: {
										v73 = fla((fp as u64).wrapping_add(13824), 8);
										v74 = lda_u64(a1, v69);
										v75 = add64(a1, splat64(72u64 as u64));
										v76 = lda_u64(a1, v69);
										v77 = if96168648d74a46c(cx, fp.wrapping_add(28672), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v76[0], v76[1], v76[2], v76[3], v75[0], v75[1], v75[2], v75[3], a2[0], a2[1]);
										v78 = { let c0: R<2> = splat(v43 as u32); i1de3a50fd91a1db3(cx, fp.wrapping_add(28672), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v74[0], v74[1], v74[2], v74[3], v75[0], v75[1], v75[2], v75[3], v77[0], v77[1], c0[0], c0[1], v73[0], v73[1], v73[2], v73[3]) };
										v79 = fla((fp as u64).wrapping_add(15104), 24);
										ib4ffc253b3a87b76(cx, fp.wrapping_add(16384), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v43, v79[0], v79[1], v79[2], v79[3]);
										v81 = ceq_r(v78, splat(4u32 as u32));
										v83 = orr_r(v81, ceq_r(v78, splat(5u32 as u32)));
										v84 = v83;
										v85 = and_r(v69, v84);
										v86 = any(&v85);
										if v86 {
											v97 = ld64n((fp as u64).wrapping_add(13824) as u64);
											v98 = fla((fp as u64).wrapping_add(14336), 8);
											v99 = i7cf8b6b8569c7679(cx, fp.wrapping_add(16384), v85[0], v85[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v43, v97[0], v97[1], v97[2], v97[3], v98[0], v98[1], v98[2], v98[3]);
											v100 = bsl_r(v85, v99, v83);
											v103 = v100;
											break 'b21;
										} else {
											v103 = v83;
											break 'b21;
										}
									}
									'b31: {
										v104 = v103;
										v105 = and_r(v69, v104);
										v106 = bic_r(v69, v104);
										v107 = any(&v105);
										if v107 {
											v109 = fla((fp as u64).wrapping_add(14336), 8);
											v110 = ld64n((fp as u64).wrapping_add(14336) as u64);
											v111 = { let c0: R<4> = splat64(65536u64 as u64); i4ff0ee04162d288b(cx, fp.wrapping_add(16384), v105[0], v105[1], v110[0], v110[1], v110[2], v110[3], c0[0], c0[1], c0[2], c0[3]) };
											v112 = bsl_w(v105, v111, v44);
											v113 = bsl_r(v105, splat(1u32 as u32), v45);
											(v116, v117) = (v112, v113);
											break 'b31;
										} else {
											(v116, v117) = (v44, v45);
											break 'b31;
										}
									}
									'b39: {
										v118 = any(&v106);
										if v118 {
											'b42: {
												v120 = ld_u64(((fp as u64).wrapping_add(15104)) as *const u8, iota(0), 24);
												v122 = eq64(v120, splat64(0u64 as u64));
												v123 = and_r(v106, v122);
												v124 = bic_r(v106, v122);
												v125 = any(&v123);
												if v125 {
													v139 = i07c44e30126233ed(cx, fp.wrapping_add(16384), v123[0], v123[1], a5[0], a5[1], a5[2], a5[3], 65536u64);
													v140 = bsl_w(v123, v139, v116);
													v141 = bsl_r(v123, splat(4u32 as u32), v117);
													(v144, v145) = (v140, v141);
													break 'b42;
												} else {
													(v144, v145) = (v116, v117);
													break 'b42;
												}
											}
											v146 = any(&v124);
											if v146 {
												v148 = fla((fp as u64).wrapping_add(15120), 24);
												v149 = ld_u64(((fp as u64).wrapping_add(15120)) as *const u8, iota(0), 24);
												v150 = { let c0: R<4> = splat64(65536u64 as u64); i4ff0ee04162d288b(cx, fp.wrapping_add(16384), v124[0], v124[1], v149[0], v149[1], v149[2], v149[3], c0[0], c0[1], c0[2], c0[3]) };
												v151 = ld_u64(((fp as u64).wrapping_add(15104)) as *const u8, iota(0), 24);
												v153 = bsl_w(v124, bsl_w(v124, { let w0 = l64(v150); let w1 = l64(v151); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v144);
												v154 = bsl_r(v124, splat(2u32 as u32), v145);
												(v128, v129) = (v153, v154);
												break 'b39;
											} else {
												(v128, v129) = (v144, v145);
												break 'b39;
											}
										} else {
											(v128, v129) = (v116, v117);
											break 'b39;
										}
									}
									v130 = ceq_r(v46, splat(4294967295u32 as u32));
									v133 = orr_r(v130, lt64(v128, v47));
									v134 = and_r(v69, v133);
									v135 = bsl_w(v134, v128, v47);
									v136 = bsl_r(v134, v129, v48);
									v137 = bsl_r(v134, splat(v43 as u32), v46);
									(v89, v90, v91, v92, v93) = (v128, v129, v137, v135, v136);
									break 'b19;
								} else {
									(v89, v90, v91, v92, v93) = (v44, v45, v46, v47, v48);
									break 'b19;
								}
							}
							v94 = bic_r(v59, v33);
							v95 = any(&v94);
							if v95 {
								v157 = v43.wrapping_add(1u32);
								(v42, v43, v44, v45, v46, v47, v48) = (v94, v157, v89, v90, v91, v92, v93);
								continue 'l6;
							} else {
								(v51, v52, v53) = (v92, v93, v91);
								break 'b12;
							}
						} else {
							(v51, v52, v53) = (v47, v48, v46);
							break 'b12;
						}
					} else {
						(v51, v52, v53) = (v47, v48, v46);
						break 'b12;
					}
				}
				if v36 {
					{ let v = v52; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v212 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v35, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v212 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					(v163, v164, v165) = (v35, 0u32, v51);
					'l20: loop {
						'b30: {
							v166 = any(&v163);
							if v166 {
								v171 = clt_r(splat(v164 as u32), v23);
								v174 = and_r(v171, splat(if ((v164 < 16u32)) { u32::MAX } else { 0 }));
								v175 = and_r(v163, v174);
								v176 = any(&v175);
								if v176 {
									'b36: {
										v181 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((v164 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
										v184 = orr_r(v181, ceq_r(splat(v164 as u32), v53));
										v185 = and_r(v175, v184);
										v186 = bic_r(v175, v185);
										v187 = bic_r(v186, v33);
										v188 = any(&v187);
										if v188 {
											v191 = fla((fp as u64).wrapping_add(13824), 24);
											ib4ffc253b3a87b76(cx, fp.wrapping_add(16384), v187[0], v187[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1], v164, v191[0], v191[1], v191[2], v191[3]);
											v193 = fla((fp as u64).wrapping_add(13832), 24);
											v194 = ld_u64(((fp as u64).wrapping_add(13832)) as *const u8, iota(0), 24);
											v196 = lt64(splat64(1u64 as u64), v194);
											v197 = bic_r(v187, v196);
											v198 = bsl_w(v197, splat64(1u64 as u64), v194);
											v200 = bsl_w(v187, bsl_w(v187, { let w0 = l64(v165); let w1 = l64(v198); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])), v165);
											v203 = v200;
											break 'b36;
										} else {
											v203 = v165;
											break 'b36;
										}
									}
									v204 = bic_r(v175, v33);
									v205 = any(&v204);
									if v205 {
										v207 = v164.wrapping_add(1u32);
										(v163, v164, v165) = (v204, v207, v203);
										continue 'l20;
									} else {
										v168 = v203;
										break 'b30;
									}
								} else {
									v168 = v165;
									break 'b30;
								}
							} else {
								v168 = v165;
								break 'b30;
							}
						}
						v169 = bsl_w(v35, v168, v34);
						v40 = v169;
						break 'b7;
					}
				} else {
					v40 = v34;
					break 'b7;
				}
			}
		} else {
			v40 = v34;
			break 'b7;
		}
	}
	return v40;
}

/// `merge_ranks`'s chunk of every lane.
pub(super) unsafe fn id9d70b2201e1fa79(cx: Cx) {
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
	i723d428b8325a29a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `plan_lines_fold_inner`, called.
pub(super) unsafe extern "C" fn id9e95c4e15638d2c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
						{ let c0: R<4> = splat64(v118 as u64); let c1: R<4> = splat64(v124 as u64); i6439503b82ea7390(cx, fp.wrapping_add(27648), v102[0], v102[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v127, v130, v93[0], v93[1]) };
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

/// `uglycl_gate_run`'s chunk of every lane.
pub(super) unsafe fn ida28c5c3d7d7c610(cx: Cx) {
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
	ief98b88a9a7fdc7b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wv_xvalue`, called.
pub(super) unsafe extern "C" fn ida29c308445625c4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v115: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: u32;
	let mut v153: u32;
	let mut v154: i32;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u32;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = 0i64;
		v32 = (((a0.wrapping_add(232u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v41 = and_r(a1, splat(255u32 as u32));
		v43 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v47 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(253u32 as u32));
		v48 = and_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			v51 = add_r(splat(4u32 as u32), v41);
			v53 = (((v34.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v57 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v53.wrapping_mul(v36) as u32), v51)));
			v60 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v48, v57), 1);
			v62 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v60));
			v65 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v48, v62), 1);
			v66 = v65;
			(v69, v70) = (v48, v66);
			break 'b3;
		} else {
			(v69, v70) = (v10, splat64(v17 as u64));
			break 'b3;
		}
	}
	'b8: {
		v71 = bic_r(v3, v69);
		v72 = any(&v71);
		if v72 {
			'b9: {
				v74 = v34.wrapping_add(324u64);
				v75 = (((v74 as u64)) as *const u32).read_unaligned();
				v82 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v75.wrapping_mul(v36).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v83 = i68a085e85e13ab9c(cx, fp.wrapping_add(12288), v71[0], v71[1], v38, v82, v41[0], v41[1]);
				v84 = add_r(v83, splat(4u32 as u32));
				v87 = ldg_u32_o((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v71, v84), 1);
				v88 = i05ad92b8f2721b41(cx, fp.wrapping_add(12288), v71[0], v71[1], v40, v87[0], v87[1]);
				v89 = add_r(v83, splat(12u32 as u32));
				v91 = add64(splat64(v38 as u64), cat_w(v89, R([vdupq_n_u32(0); 2])));
				v92 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v71, v89), 1);
				v96 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v92.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v97 = and_r(v71, v96);
				v98 = bic_r(v71, v96);
				v99 = any(&v97);
				if v99 {
					v105 = i2dd86d2bc222c0dc(cx, fp.wrapping_add(12288), v97[0], v97[1], v40, a0.wrapping_add(208u64), v88[0], v88[1]);
					v108 = v105;
					break 'b9;
				} else {
					v108 = splat(v16 as u32);
					break 'b9;
				}
			}
			'b12: {
				v109 = bsl_r(v98, splat(4294967295u32 as u32), v108);
				v111 = cne_r(v109, splat(4294967295u32 as u32));
				v112 = and_r(v71, v111);
				v113 = any(&v112);
				if v113 {
					v115 = a0.wrapping_add(208u64);
					v116 = (fp as u64).wrapping_add(17920);
					core::ptr::copy((v115 as u64) as *const u8, (v116 as u64) as *mut u8, 56);
					v118 = (((v116 as u64)) as *const u64).read_unaligned();
					v119 = (fp as u64).wrapping_add(17952);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = add_r(splat(v120 as u32), v109);
					v125 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v112, v121), 4);
					v126 = if29bf7ac1a461212(cx, fp.wrapping_add(20480), v112[0], v112[1], a0, v125[0], v125[1]);
					v127 = add_r(splat(4u32 as u32), v41);
					v128 = (((v74 as u64)) as *const u32).read_unaligned();
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v128.wrapping_mul(v36) as u32), v127)));
					v135 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v112, v132), 1);
					v136 = i6df3337434839141(cx, fp.wrapping_add(12288), v112[0], v112[1], v126[0], v126[1], v126[2], v126[3], v135[0], v135[1], v43[0], v43[1]);
					v137 = bsl_w(v112, v136, v70);
					v138 = orr_r(v69, v112);
					(v141, v142) = (v138, v137);
					break 'b12;
				} else {
					(v141, v142) = (v69, v70);
					break 'b12;
				}
			}
			v143 = bic_r(v71, v141);
			v144 = any(&v143);
			if v144 {
				'b17: {
					v146 = (((v74 as u64)) as *const u32).read_unaligned();
					v153 = (((v34.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v146.wrapping_mul(v36).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v154 = (v153 as i32);
					v155 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v143, v89), 1);
					v158 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v155.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
					v159 = v158;
					v160 = and_r(v143, v159);
					v161 = any(&v160);
					if v161 {
						v164 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v160, v89), 1);
						v168 = bsl_r(v160, cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), v158);
						v171 = v168;
						break 'b17;
					} else {
						v171 = v158;
						break 'b17;
					}
				}
				'b20: {
					v172 = v171;
					v173 = and_r(v143, v172);
					v175 = bsl_r(v173, splat(v154.wrapping_neg() as u32), splat(v154 as u32));
					v176 = add_r(splat(4u32 as u32), v41);
					v177 = (((v74 as u64)) as *const u32).read_unaligned();
					v181 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(v177.wrapping_mul(v36) as u32), v176)));
					v184 = ldg_u32_o((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v143, v181), 1);
					v185 = a0.wrapping_add(208u64);
					v186 = i86241acc8073d2db(cx, fp.wrapping_add(12288), v143[0], v143[1], v40, v185, v88[0], v88[1]);
					v188 = cne_r(and_r(v184, splat(2147483648u32 as u32)), splat(0u32 as u32));
					v191 = and_r(v188, cne_r(v186, splat(4294967295u32 as u32)));
					v192 = and_r(v143, v191);
					v193 = any(&v192);
					if v193 {
						v195 = i724b3a9c4450ee84(cx, fp.wrapping_add(12288), v192[0], v192[1], a0, v185, v186[0], v186[1], v184[0], v184[1], v43[0], v43[1]);
						v196 = bsl_w(v192, v195, v142);
						v197 = orr_r(v141, v192);
						(v200, v201) = (v197, v196);
						break 'b20;
					} else {
						(v200, v201) = (v141, v142);
						break 'b20;
					}
				}
				v202 = bic_r(v143, v200);
				v203 = any(&v202);
				if v203 {
					'b25: {
						v205 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v202, v89), 1);
						v207 = cne_r(and_r(v205, splat(536870912u32 as u32)), splat(0u32 as u32));
						v211 = and_r(v207, cne_r(and_r(v184, splat(1073741824u32 as u32)), splat(0u32 as u32)));
						v212 = and_r(v202, v211);
						v213 = any(&v212);
						if v213 {
							v216 = add_r(v83, splat(8u32 as u32));
							v219 = ldg_u32_o((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v212, v216), 1);
							v221 = ceq_r(v43, sub_r(v219, splat(1u32 as u32)));
							v224 = orr_r(v221, ceq_r(v184, splat(2147483647u32 as u32)));
							v225 = and_r(v212, v224);
							v226 = bsl_w(v225, splat64((0i64 as i64) as u64), v201);
							v227 = orr_r(v200, v225);
							v228 = bic_r(v212, v227);
							v230 = bsl_r(v228, sub_r(R([vdupq_n_u32(0); 2]), v175), v175);
							v232 = bsl_r(v228, and_r(v184, splat(1073741823u32 as u32)), v184);
							(v235, v236, v237, v238) = (v227, v230, v232, v226);
							break 'b25;
						} else {
							(v235, v236, v237, v238) = (v200, v175, v184, v201);
							break 'b25;
						}
					}
					v239 = bic_r(v202, v235);
					v240 = any(&v239);
					if v240 {
						v242 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v239, v89), 1);
						v245 = { let c0: R<2> = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v242.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)); i10c1fc0268dce120(cx, fp.wrapping_add(12288), v239[0], v239[1], a0, v88[0], v88[1], c0[0], c0[1], v236[0], v236[1]) };
						v246 = i2e6046e875778feb(cx, fp.wrapping_add(12288), v239[0], v239[1], a0, v40, v88[0], v88[1], v245[0], v245[1], v237[0], v237[1], v43[0], v43[1]);
						v247 = bsl_w(v239, v246, v238);
						v102 = v247;
						break 'b8;
					} else {
						v102 = v238;
						break 'b8;
					}
				} else {
					v102 = v201;
					break 'b8;
				}
			} else {
				v102 = v142;
				break 'b8;
			}
		} else {
			v102 = v70;
			break 'b8;
		}
	}
	return v102;
}

/// `phase_encwords`, called.
pub(super) unsafe extern "C" fn ida49649be7afcf75(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v168: u64;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v116: R<4>;
	let mut v120: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v159: R<4>;
	let mut v163: R<4>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v142: R<4>;
	let mut v145: R<2>;
	let mut v149: R<2>;
	let mut v153: R<4>;
	let mut v155: R<4>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32_o(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 2]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32_o(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 2]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32_o(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32_o(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32_o(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32_o(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32_o(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32_o(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((fp as u64).wrapping_add(14592), 4);
			v168 = (fp as u64).wrapping_add(14592);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((fp as u64).wrapping_add(15616), 4);
			v83 = (l64(v21)[first(&v2) & 7] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				ia0e134d241124dc3(cx, fp.wrapping_add(18432), v2[0], v2[1], v21[0], v21[1], v21[2], v21[3], v77[0], v77[1], v81[0], v81[1], v66[0], v66[1]);
				v116 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i47740d06f0626428(cx, fp.wrapping_add(18432), v2[0], v2[1], v83, v77[0], v77[1], v81[0], v81[1], v66[0], v66[1]);
				v120 = fla((fp as u64).wrapping_add(23552), 4);
				cpyw((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyw((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((fp as u64).wrapping_add(16640), 4);
					v128 = (l64(v21)[first(&v124) & 7] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						ieaba557a0fc3cdd4(cx, fp.wrapping_add(18432), v124[0], v124[1], v21[0], v21[1], v21[2], v21[3], v56[0], v56[1], v61[0], v61[1]);
						v159 = fla((fp as u64).wrapping_add(23552), 4);
						cpyw((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						i23b257954309ade4(cx, fp.wrapping_add(18432), v124[0], v124[1], v128, v56[0], v56[1], v61[0], v61[1]);
						v163 = fla((fp as u64).wrapping_add(23552), 4);
						cpyw((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyw((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
		v145 = lda_u32_o(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 2]))), v2);
		v149 = lo::<2, 4>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 2])));
		v155 = { let c0: R<2> = bsl_r(v80, splat(0u32 as u32), v61); i26acf3149c3791d6(cx, fp.wrapping_add(18432), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v41[0], v41[1], v168, v46[0], v46[1], c0[0], c0[1], v72[0], v72[1]) };
		sta_u64_o(v153, v2, v155);
		return ;
	}
}

/// `made_text`, called.
pub(super) unsafe extern "C" fn ida6f79aeeeb37940(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v43: bool;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	'b3: {
		v3 = k;
		v14 = 384u32.wrapping_add(16u32.wrapping_mul(a2));
		v18 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v14.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v43 = false;
			break 'b3;
		} else {
			v26 = 328u32.wrapping_add(v18);
			v27 = v26.wrapping_add(v22);
			v28 = (fp as u64).wrapping_add(3840);
			core::ptr::write_bytes((v28 as u64) as *mut u8, 0, 24);
			(((v28 as u64)) as *mut u64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(3848);
			(((v31 as u64)) as *mut u32).write_unaligned(v26);
			v33 = (fp as u64).wrapping_add(3852);
			(((v33 as u64)) as *mut u32).write_unaligned(v27);
			v35 = (fp as u64).wrapping_add(3856);
			(((v35 as u64)) as *mut u8).write_unaligned((false as u8));
			v37 = (fp as u64).wrapping_add(4608);
			core::ptr::copy((v28 as u64) as *const u8, (v37 as u64) as *mut u8, 24);
			v39 = (fp as u64).wrapping_add(1792);
			core::ptr::copy((v37 as u64) as *const u8, (v39 as u64) as *mut u8, 24);
			core::ptr::copy((v39 as u64) as *const u8, (a3 as u64) as *mut u8, 24);
			v43 = true;
			break 'b3;
		}
	}
	return v43;
}

/// `replaced_one`, called.
pub(super) unsafe extern "C" fn ida7af93ffca4e3aa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v141: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v75: R<2>;
	let mut v149: R<2>;
	let mut v191: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v151: u32;
	let mut v156: u64;
	let mut v157: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v95: R<2>;
	let mut v152: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v170: u32;
	let mut v213: R<2>;
	let mut v103: R<2>;
	let mut v138: R<2>;
	let mut v219: R<4>;
	let mut v223: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v232: bool;
	let mut v303: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v301: u32;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v226: R<2>;
	let mut v130: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v249: R<2>;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v255: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v372: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v257: R<2>;
	let mut v292: R<2>;
	let mut v374: u32;
	let mut v379: R<2>;
	let mut v381: u64;
	let mut v382: R<2>;
	let mut v320: R<2>;
	let mut v259: R<2>;
	let mut v260: u32;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v324: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v395: u32;
	let mut v326: R<2>;
	let mut v361: u32;
	let mut v284: u32;
	let mut v328: R<2>;
	let mut v329: u32;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: u64;
	let mut v340: R<2>;
	let mut v330: R<2>;
	let mut v331: R<4>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v353: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 2]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((fp as u64).wrapping_add(7680), 376);
									v62 = fla((fp as u64).wrapping_add(19712), 376);
									i60d41c248a7d3493(cx, fp.wrapping_add(45056), v40[0], v40[1], a0, a1, a2, a3[0], a3[1], a5);
									v64 = fla((fp as u64).wrapping_add(64000), 376);
									cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(64000), &v40, 376);
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19712), &v40, 376);
									v67 = i49db7556fa0d32ca(cx, fp.wrapping_add(45056), v40[0], v40[1], v61[0], v61[1], v61[2], v61[3]);
									(v70, v71, v72) = (v40, v67, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v73 = any(&v70);
											if v73 {
												v81 = cne_r(v71, splat(4294967295u32 as u32));
												v82 = and_r(v70, v81);
												v83 = any(&v82);
												if v83 {
													'b45: {
														v86 = icbe46f4311029430(cx, fp.wrapping_add(45056), v82[0], v82[1], a0, a1, v71[0], v71[1], a2, a3[0], a3[1], a5);
														v87 = v86;
														v88 = and_r(v82, v87);
														v89 = any(&v88);
														if v89 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v89 {
																			if ((0u32 < a4)) {
																				(v105, v106) = (v88, 0u32);
																				'l69: loop {
																					v107 = add_r(a7, v72);
																					v108 = { let c0: R<2> = splat(a1 as u32); let c1: R<2> = splat(v106 as u32); icbbcf51a01f2d7f4(cx, fp.wrapping_add(45056), v105[0], v105[1], a0, c0[0], c0[1], v71[0], v71[1], c1[0], c1[1]) };
																					i66de3f004b0ce84b(cx, fp.wrapping_add(45056), v105[0], v105[1], a6, v107[0], v107[1], v106, v108[0], v108[1], v108[2], v108[3]);
																					v110 = bic_r(v105, v29);
																					v111 = any(&v110);
																					if v111 {
																						v130 = v106.wrapping_add(1u32);
																						if v111 {
																							if ((v130 < a4)) {
																								(v105, v106) = (v110, v130);
																								continue 'l69;
																							} else {
																								break 'b63;
																							}
																						} else {
																							break 'b63;
																						}
																					} else {
																						break 'b63;
																					}
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v113 = bic_r(v88, v29);
																	v114 = add_r(a7, v72);
																	v116 = (((base_on(&v113, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v117 = mul_r(splat(4u32 as u32), v114);
																	{ let i = words2(v117); stj_u32(v113, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v116 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i87b854292e080df3(cx, fp.wrapping_add(46592), v113[0], v113[1], a6, v114[0], v114[1], (-1i64 as i32));
																	v101 = v113;
																	break 'b54;
																} else {
																	v101 = v88;
																	break 'b54;
																}
															}
															v103 = bsl_r(v101, add_r(v72, splat(1u32 as u32)), v72);
															v95 = v103;
															break 'b45;
														} else {
															v95 = v72;
															break 'b45;
														}
													}
													v96 = bic_r(v82, v29);
													v97 = any(&v96);
													if v97 {
														v138 = i49db7556fa0d32ca(cx, fp.wrapping_add(45056), v96[0], v96[1], v61[0], v61[1], v61[2], v61[3]);
														(v70, v71, v72) = (v96, v138, v95);
														continue 'l18;
													} else {
														v75 = v95;
														break 'b31;
													}
												} else {
													v75 = v72;
													break 'b31;
												}
											} else {
												v75 = v72;
												break 'b31;
											}
										}
										v76 = bic_r(v40, v29);
										v77 = bsl_r(v76, v75, splat(0u32 as u32));
										v78 = orr_r(v29, v76);
										(v49, v50) = (v78, v77);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v141 = (a1 == 4294967295u32);
				if v141 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v151 = 0u32;
										'l39: loop {
											v152 = ie1691c7da75cbff1(cx, fp.wrapping_add(45056), v51[0], v51[1], a2, a3[0], a3[1], v151);
											i66de3f004b0ce84b(cx, fp.wrapping_add(45056), v51[0], v51[1], a6, a7[0], a7[1], v151, v152[0], v152[1], v152[2], v152[3]);
											if v52 {
												v170 = v151.wrapping_add(1u32);
												if v52 {
													if ((v170 < a4)) {
														v151 = v170;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v156 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v157 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v156 as u64)).wrapping_add((a6 as u64))) as *mut u8, v157, 1, v51, splat((1i64 as i32) as u32));
							i87b854292e080df3(cx, fp.wrapping_add(46592), v51[0], v51[1], a6, a7[0], a7[1], (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v149 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v149;
					break 'b5;
				} else {
					if v52 {
						v178 = fla((fp as u64).wrapping_add(7424), 376);
						v179 = fla((fp as u64).wrapping_add(19456), 376);
						i60d41c248a7d3493(cx, fp.wrapping_add(45056), v51[0], v51[1], a0, a1, a2, a3[0], a3[1], a5);
						v181 = fla((fp as u64).wrapping_add(64000), 376);
						cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(64000), &v51, 376);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19456), &v51, 376);
						v184 = i49db7556fa0d32ca(cx, fp.wrapping_add(45056), v51[0], v51[1], v178[0], v178[1], v178[2], v178[3]);
						(v187, v188, v189, v190) = (v51, v184, v50, v49);
						'l28: loop {
							'b42: {
								v191 = any(&v187);
								if v191 {
									v199 = cne_r(v188, splat(4294967295u32 as u32));
									v200 = and_r(v187, v199);
									v201 = any(&v200);
									if v201 {
										v204 = icbe46f4311029430(cx, fp.wrapping_add(45056), v200[0], v200[1], a0, a1, v188[0], v188[1], a2, a3[0], a3[1], a4);
										v205 = v204;
										v206 = and_r(v200, v205);
										v207 = bsl_r(v206, splat(0u32 as u32), v189);
										v208 = orr_r(v190, v206);
										v209 = bic_r(v200, v208);
										v210 = any(&v209);
										if v210 {
											v213 = i49db7556fa0d32ca(cx, fp.wrapping_add(45056), v209[0], v209[1], v178[0], v178[1], v178[2], v178[3]);
											(v187, v188, v189, v190) = (v209, v213, v207, v208);
											continue 'l28;
										} else {
											(v193, v194) = (v208, v207);
											break 'b42;
										}
									} else {
										(v193, v194) = (v190, v189);
										break 'b42;
									}
								} else {
									(v193, v194) = (v190, v189);
									break 'b42;
								}
							}
							v195 = bic_r(v51, v193);
							v196 = any(&v195);
							if v196 {
								'b77: {
									if ((a5 > 0u32)) {
										v219 = fla((fp as u64).wrapping_add(31744), 376);
										i60d41c248a7d3493(cx, fp.wrapping_add(45056), v195[0], v195[1], a0, a1, a2, a3[0], a3[1], a5);
										cpyb((fp as u64).wrapping_add(31744), (fp as u64).wrapping_add(64000), &v195, 376);
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31744), &v195, 376);
										v223 = i49db7556fa0d32ca(cx, fp.wrapping_add(45056), v195[0], v195[1], v178[0], v178[1], v178[2], v178[3]);
										(v229, v230, v231) = (v195, v223, splat(0u32 as u32));
										'l66: loop {
											v232 = any(&v229);
											if v232 {
												v235 = cne_r(v230, splat(4294967295u32 as u32));
												v236 = and_r(v229, v235);
												v237 = any(&v236);
												if v237 {
													'b92: {
														v240 = icbe46f4311029430(cx, fp.wrapping_add(45056), v236[0], v236[1], a0, a1, v230[0], v230[1], a2, a3[0], a3[1], a5);
														v241 = v240;
														v242 = and_r(v236, v241);
														v243 = any(&v242);
														if v243 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v243 {
																			if ((0u32 < a4)) {
																				(v259, v260) = (v242, 0u32);
																				'l114: loop {
																					v261 = add_r(a7, v231);
																					v262 = id85424c7ffd1f0f4(cx, fp.wrapping_add(45056), v259[0], v259[1], a0, a1, v230[0], v230[1], v260);
																					i66de3f004b0ce84b(cx, fp.wrapping_add(45056), v259[0], v259[1], a6, v261[0], v261[1], v260, v262[0], v262[1], v262[2], v262[3]);
																					v264 = bic_r(v259, v193);
																					v265 = any(&v264);
																					if v265 {
																						v284 = v260.wrapping_add(1u32);
																						if v265 {
																							if ((v284 < a4)) {
																								(v259, v260) = (v264, v284);
																								continue 'l114;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v267 = bic_r(v242, v193);
																	v268 = add_r(a7, v231);
																	v270 = (((base_on(&v267, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v271 = mul_r(splat(4u32 as u32), v268);
																	{ let i = words2(v271); stj_u32(v267, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v270 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i87b854292e080df3(cx, fp.wrapping_add(46592), v267[0], v267[1], a6, v268[0], v268[1], (-1i64 as i32));
																	v255 = v267;
																	break 'b99;
																} else {
																	v255 = v242;
																	break 'b99;
																}
															}
															v257 = bsl_r(v255, add_r(v231, splat(1u32 as u32)), v231);
															v249 = v257;
															break 'b92;
														} else {
															v249 = v231;
															break 'b92;
														}
													}
													v250 = bic_r(v236, v193);
													v251 = any(&v250);
													if v251 {
														v292 = i49db7556fa0d32ca(cx, fp.wrapping_add(45056), v250[0], v250[1], v178[0], v178[1], v178[2], v178[3]);
														(v229, v230, v231) = (v250, v292, v249);
														continue 'l66;
													} else {
														v226 = v249;
														break 'b77;
													}
												} else {
													v226 = v231;
													break 'b77;
												}
											} else {
												v226 = v231;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v141 {
												v303 = 0u32;
												break 'b72;
											} else {
												v296 = (fp as u64).wrapping_add(50944);
												i31b3a3c2fac97994(cx, fp.wrapping_add(54272), v195[0], v195[1], a0, a1);
												v298 = (fp as u64).wrapping_add(62976);
												core::ptr::copy((v298 as u64) as *const u8, (v296 as u64) as *mut u8, 80);
												v301 = (((v296.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v303 = v301;
												break 'b72;
											}
										}
										if v196 {
											if ((0u32 < v303)) {
												(v305, v306) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v307 = id0ead6a12a2cd1ca(cx, fp.wrapping_add(45056), v195[0], v195[1], a0, a1, v305);
														v308 = v307;
														v309 = and_r(v195, v308);
														v310 = any(&v309);
														if v310 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v310 {
																			if ((0u32 < a4)) {
																				(v328, v329) = (v309, 0u32);
																				'l135: loop {
																					v330 = add_r(a7, v306);
																					v331 = id825ee3d033af780(cx, fp.wrapping_add(45056), v328[0], v328[1], a0, a1, v305, v329);
																					i66de3f004b0ce84b(cx, fp.wrapping_add(45056), v328[0], v328[1], a6, v330[0], v330[1], v329, v331[0], v331[1], v331[2], v331[3]);
																					v333 = bic_r(v328, v193);
																					v334 = any(&v333);
																					if v334 {
																						v353 = v329.wrapping_add(1u32);
																						if v334 {
																							if ((v353 < a4)) {
																								(v328, v329) = (v333, v353);
																								continue 'l135;
																							} else {
																								break 'b128;
																							}
																						} else {
																							break 'b128;
																						}
																					} else {
																						break 'b128;
																					}
																				}
																			} else {
																				break 'b128;
																			}
																		} else {
																			break 'b128;
																		}
																	}
																	v336 = bic_r(v309, v193);
																	v337 = add_r(a7, v306);
																	v339 = (((base_on(&v336, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v340 = mul_r(splat(4u32 as u32), v337);
																	{ let i = words2(v340); stj_u32(v336, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v339 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i87b854292e080df3(cx, fp.wrapping_add(46592), v336[0], v336[1], a6, v337[0], v337[1], (-1i64 as i32));
																	v324 = v336;
																	break 'b119;
																} else {
																	v324 = v309;
																	break 'b119;
																}
															}
															v326 = bsl_r(v324, add_r(v306, splat(1u32 as u32)), v306);
															v320 = v326;
															break 'b113;
														} else {
															v320 = v306;
															break 'b113;
														}
													}
													if v196 {
														v361 = v305.wrapping_add(1u32);
														if v196 {
															if ((v361 < v303)) {
																(v305, v306) = (v361, v320);
																continue 'l96;
															} else {
																v226 = v320;
																break 'b77;
															}
														} else {
															v226 = v320;
															break 'b77;
														}
													} else {
														v226 = v320;
														break 'b77;
													}
												}
											} else {
												v226 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v226 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v196 {
												if ((0u32 < a4)) {
													v374 = 0u32;
													'l110: loop {
														v375 = add_r(a7, v226);
														v376 = ie1691c7da75cbff1(cx, fp.wrapping_add(45056), v195[0], v195[1], a2, a3[0], a3[1], v374);
														i66de3f004b0ce84b(cx, fp.wrapping_add(45056), v195[0], v195[1], a6, v375[0], v375[1], v374, v376[0], v376[1], v376[2], v376[3]);
														if v196 {
															v395 = v374.wrapping_add(1u32);
															if v196 {
																if ((v395 < a4)) {
																	v374 = v395;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v379 = add_r(a7, v226);
										v381 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v382 = mul_r(splat(4u32 as u32), v379);
										stg_u32_o((0u64.wrapping_add((v381 as u64)).wrapping_add((a6 as u64))) as *mut u8, v382, 1, v195, splat((1i64 as i32) as u32));
										i87b854292e080df3(cx, fp.wrapping_add(46592), v195[0], v195[1], a6, v379[0], v379[1], (1i64 as i32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v372 = bsl_r(v195, add_r(v226, splat(1u32 as u32)), v194);
								v44 = v372;
								break 'b5;
							} else {
								v44 = v194;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `ch_bound`, called.
pub(super) unsafe extern "C" fn idaa9f43c95795574(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v22: R<2>;
	let mut v43: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v97: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v27, v33), 1);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v72 = add_r(a1, mul_r(splat(4u32 as u32), v61));
												v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v72), 1);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v89), 1);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 2]));
													v94 = add_r(v89, splat(4u32 as u32));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v78, v94), 1);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `ord_rank`, called.
pub(super) unsafe extern "C" fn idab5f7ef74d5bcbf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = { let c0: R<2> = add_r(splat(v10 as u32), a2); ie05f751f18f66501(cx, fp.wrapping_add(10240), v34[0], v34[1], a0, v38[0], v38[1], c0[0], c0[1]) };
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v51 = add_r(v20, splat(1u32 as u32));
						(v19, v20, v21) = (v28, v51, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `wv_holds_key`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn idaba5d5202b07093(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v4: R<2>;
	let mut v14: u32;
	let mut v19: i64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<4>;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<4>;
	let mut v99: R<4>;
	let mut v102: R<4>;
	let mut v97: R<4>;
	let mut v103: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v120: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v126: bool;
	let mut v137: bool;
	let mut v128: R<4>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v155: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v157: R<2>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v202: R<2>;
	let mut v186: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v199: u32;
	'b5: {
		v4 = k;
		v14 = 0u32;
		v19 = 0i64;
		v21 = ceq_r(a3, splat(4294967295u32 as u32));
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = lda_u64(add64(a0, splat64(176u64 as u64)), v23);
				v31 = lda_u32_o(add64(v27, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
				v32 = sub_r(v31, splat(1u32 as u32));
				v33 = fla((fp as u64).wrapping_add(10752), 376);
				v34 = fla((fp as u64).wrapping_add(22784), 376);
				v35 = (l64(a0)[first(&v23) & 7] as u64);
				v37 = eq64(a0, splat64(v35 as u64));
				v38 = bic_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					i16b847ef2c7bed2c(cx, fp.wrapping_add(36352), v23[0], v23[1], a0[0], a0[1], a0[2], a0[3], a3[0], a3[1]);
					v45 = fla((fp as u64).wrapping_add(54272), 376);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(54272), &v23, 376);
					break 'b6;
				} else {
					i907f945bd575aafa(cx, fp.wrapping_add(36352), v23[0], v23[1], v35, a3[0], a3[1]);
					v49 = fla((fp as u64).wrapping_add(54272), 376);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(54272), &v23, 376);
					break 'b6;
				}
			}
			'b9: {
				cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(22784), &v23, 376);
				v53 = fla((fp as u64).wrapping_add(11056), 376);
				v55 = clt_r(v32, splat(2u32 as u32));
				v56 = bic_r(v23, v55);
				stj_u32(v23, bsl_r(v56, splat(2u32 as u32), v32), |j| (((fp as u64).wrapping_add(11056)).wrapping_add(j as u64 * 376)) as *mut u8);
				v59 = fla((fp as u64).wrapping_add(11032), 376);
				v60 = add64(a0, splat64(184u64 as u64));
				v61 = lda_u64(v60, v23);
				v62 = { let c0: R<2> = splat(0u32 as u32); i5d2fa4280fb0cc1e(cx, fp.wrapping_add(36352), v23[0], v23[1], v61[0], v61[1], v61[2], v61[3], a2[0], a2[1], c0[0], c0[1]) };
				v63 = cat_w(v62, R([vdupq_n_u32(0); 2]));
				v65 = cgt_r(v32, splat(1u32 as u32));
				v66 = and_r(v23, v65);
				v67 = bic_r(v23, v65);
				v68 = any(&v66);
				if v68 {
					v70 = lda_u64(v60, v66);
					v71 = { let c0: R<2> = splat(1u32 as u32); i5d2fa4280fb0cc1e(cx, fp.wrapping_add(36352), v66[0], v66[1], v70[0], v70[1], v70[2], v70[3], a2[0], a2[1], c0[0], c0[1]) };
					v74 = v71;
					break 'b9;
				} else {
					v74 = splat(v14 as u32);
					break 'b9;
				}
			}
			'b14: {
				stj_u64(v23, orr_r(v63, shl64(cat_w(bsl_r(v67, splat(0u32 as u32), v74), R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11032)).wrapping_add(j as u64 * 376)) as *mut u8);
				v80 = fla((fp as u64).wrapping_add(11016), 376);
				v82 = cgt_r(v32, splat(0u32 as u32));
				v83 = and_r(v23, v82);
				v84 = bic_r(v23, v82);
				v85 = any(&v83);
				if v85 {
					'b15: {
						v88 = ceq_r(a5, splat(4294967295u32 as u32));
						v89 = and_r(v83, v88);
						v90 = bic_r(v83, v88);
						v91 = any(&v89);
						if v91 {
							v99 = { let c0: R<2> = splat(0u32 as u32); i4a321ac5b56f870e(cx, fp.wrapping_add(47616), v89[0], v89[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
							v102 = v99;
							break 'b15;
						} else {
							v102 = splat64(v19 as u64);
							break 'b15;
						}
					}
					v103 = any(&v90);
					if v103 {
						v105 = lda_u64(v60, v90);
						v106 = { let c0: R<2> = splat(0u32 as u32); i3111bf42bbcfc2a0(cx, fp.wrapping_add(47616), v90[0], v90[1], a0[0], a0[1], a0[2], a0[3], v105[0], v105[1], v105[2], v105[3], a2[0], a2[1], a4[0], a4[1], a5[0], a5[1], c0[0], c0[1]) };
						v107 = bsl_w(v90, v106, v102);
						v94 = v107;
						break 'b14;
					} else {
						v94 = v102;
						break 'b14;
					}
				} else {
					v94 = splat64(v19 as u64);
					break 'b14;
				}
			}
			'b22: {
				stj_u64(v23, bsl_w(v84, splat64((0i64 as i64) as u64), v94), |j| (((fp as u64).wrapping_add(11016)).wrapping_add(j as u64 * 376)) as *mut u8);
				v97 = fla((fp as u64).wrapping_add(11024), 376);
				if v68 {
					'b23: {
						v111 = ceq_r(a5, splat(4294967295u32 as u32));
						v112 = and_r(v66, v111);
						v113 = bic_r(v66, v111);
						v114 = any(&v112);
						if v114 {
							v122 = { let c0: R<2> = splat(1u32 as u32); i4a321ac5b56f870e(cx, fp.wrapping_add(47616), v112[0], v112[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
							v125 = v122;
							break 'b23;
						} else {
							v125 = splat64(v19 as u64);
							break 'b23;
						}
					}
					v126 = any(&v113);
					if v126 {
						v128 = lda_u64(v60, v113);
						v129 = { let c0: R<2> = splat(1u32 as u32); i3111bf42bbcfc2a0(cx, fp.wrapping_add(47616), v113[0], v113[1], a0[0], a0[1], a0[2], a0[3], v128[0], v128[1], v128[2], v128[3], a2[0], a2[1], a4[0], a4[1], a5[0], a5[1], c0[0], c0[1]) };
						v130 = bsl_w(v113, v129, v125);
						v117 = v130;
						break 'b22;
					} else {
						v117 = v125;
						break 'b22;
					}
				} else {
					v117 = splat64(v19 as u64);
					break 'b22;
				}
			}
			stj_u64(v23, bsl_w(v67, splat64((0i64 as i64) as u64), v117), |j| (((fp as u64).wrapping_add(11024)).wrapping_add(j as u64 * 376)) as *mut u8);
			v120 = i49db7556fa0d32ca(cx, fp.wrapping_add(36352), v23[0], v23[1], v33[0], v33[1], v33[2], v33[3]);
			(v133, v134, v135, v136) = (v23, v120, v22, splat(if false { u32::MAX } else { 0 }));
			'l24: loop {
				'b31: {
					v137 = any(&v133);
					if v137 {
						v145 = cne_r(v134, splat(4294967295u32 as u32));
						v146 = and_r(v133, v145);
						v147 = any(&v146);
						if v147 {
							(v152, v153, v154) = (v146, 2u32, splat(if true { u32::MAX } else { 0 }));
							'l32: loop {
								'b37: {
									v155 = any(&v152);
									if v155 {
										v168 = and_r(clt_r(splat(v153 as u32), v32), v154);
										v169 = and_r(v152, v168);
										v170 = any(&v169);
										if v170 {
											'b42: {
												v173 = lda_u64(v60, v169);
												v174 = { let c0: R<2> = splat(v153 as u32); i3111bf42bbcfc2a0(cx, fp.wrapping_add(36352), v169[0], v169[1], a0[0], a0[1], a0[2], a0[3], v173[0], v173[1], v173[2], v173[3], a2[0], a2[1], a3[0], a3[1], v134[0], v134[1], c0[0], c0[1]) };
												v176 = ceq_r(a5, splat(4294967295u32 as u32));
												v177 = and_r(v169, v176);
												v178 = bic_r(v169, v176);
												v179 = any(&v177);
												if v179 {
													v182 = { let c0: R<2> = splat(v153 as u32); i4a321ac5b56f870e(cx, fp.wrapping_add(47616), v177[0], v177[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
													v185 = v182;
													break 'b42;
												} else {
													v185 = splat64(v19 as u64);
													break 'b42;
												}
											}
											'b45: {
												v186 = any(&v178);
												if v186 {
													v188 = lda_u64(v60, v178);
													v189 = { let c0: R<2> = splat(v153 as u32); i3111bf42bbcfc2a0(cx, fp.wrapping_add(47616), v178[0], v178[1], a0[0], a0[1], a0[2], a0[3], v188[0], v188[1], v188[2], v188[3], a2[0], a2[1], a4[0], a4[1], a5[0], a5[1], c0[0], c0[1]) };
													v190 = bsl_w(v178, v189, v185);
													v193 = v190;
													break 'b45;
												} else {
													v193 = v185;
													break 'b45;
												}
											}
											v195 = bsl_r(v169, eq64(v174, v193), v154);
											v196 = bic_r(v169, v135);
											v197 = any(&v196);
											if v197 {
												v199 = v153.wrapping_add(1u32);
												(v152, v153, v154) = (v196, v199, v195);
												continue 'l32;
											} else {
												v157 = v195;
												break 'b37;
											}
										} else {
											v157 = v154;
											break 'b37;
										}
									} else {
										v157 = v154;
										break 'b37;
									}
								}
								v158 = bic_r(v146, v135);
								v159 = v157;
								v160 = and_r(v158, v159);
								v161 = bsl_r(v160, splat(if true { u32::MAX } else { 0 }), v136);
								v162 = orr_r(v135, v160);
								v163 = bic_r(v146, v162);
								v164 = any(&v163);
								if v164 {
									v202 = i49db7556fa0d32ca(cx, fp.wrapping_add(36352), v163[0], v163[1], v33[0], v33[1], v33[2], v33[3]);
									(v133, v134, v135, v136) = (v163, v202, v162, v161);
									continue 'l24;
								} else {
									(v139, v140) = (v162, v161);
									break 'b31;
								}
							}
						} else {
							(v139, v140) = (v135, v136);
							break 'b31;
						}
					} else {
						(v139, v140) = (v135, v136);
						break 'b31;
					}
				}
				v141 = bic_r(v23, v139);
				v142 = bsl_r(v141, splat(if false { u32::MAX } else { 0 }), v140);
				v42 = v142;
				break 'b5;
			}
		} else {
			v42 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v42;
}

