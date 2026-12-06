//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_encplan_items_n`, called.
pub(super) unsafe extern "C" fn ie13c45801dae4820(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v54: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14080);
		i7da6701b559a7de3(cx, fp.wrapping_add(32256), v3[0], v3[1], a0, a1, a2, true);
		v15 = (fp as u64).wrapping_add(51712);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ie1a04c412fb097b9(cx, fp.wrapping_add(32256), v3[0], v3[1], a0, v22);
		v24 = (fp as u64).wrapping_add(22784);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32256), v3[0], v3[1], v23, v19);
		v26 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ie1a04c412fb097b9(cx, fp.wrapping_add(32256), v3[0], v3[1], a0, v29);
		v32 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = ie1a04c412fb097b9(cx, fp.wrapping_add(32256), v3[0], v3[1], a0, v32);
		v34 = (fp as u64).wrapping_add(32256);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28416);
		if646ffe564e7d69c(cx, fp.wrapping_add(32256), v3[0], v3[1], v33, v12, v38);
		v41 = (fp as u64).wrapping_add(57856);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v46 = (((v34 as u64)) as *const u64).read_unaligned();
		v48 = (((v46.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v48 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			if ((v44 != 0u32)) {
				v54 = 1u32;
				break 'b3;
			} else {
				v54 = 0u32;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `phase_kill`, called.
pub(super) unsafe extern "C" fn ie143d845a1d014de(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	'b3: {
		v2 = k;
		v18 = (((a1 as u64)) as *const u64).read_unaligned();
		v20 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v31 = mul_r(splat(4u32 as u32), a2);
		v32 = add_r(splat(v20 as u32), v31);
		v35 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v32), 1);
		v36 = if481294d06c4434c(cx, fp.wrapping_add(10240), v2[0], v2[1], a0, v22, v35[0], v35[1]);
		v37 = add_r(splat(v24 as u32), v31);
		v40 = ldg_u32_o((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v2, v37), 1);
		v41 = cne_r(v40, splat(1u32 as u32));
		v44 = and_r(v41, ceq_r(v36, splat(4294967295u32 as u32)));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(2u32 as u32)); let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v52 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
		v55 = and_r(v52, cne_r(v36, splat(4294967295u32 as u32)));
		v56 = and_r(v2, v55);
		v57 = any(&v56);
		if v57 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v64 = and_r(v52, splat(if ((v26 != 0u64)) { u32::MAX } else { 0 }));
		v65 = v64;
		v66 = and_r(v2, v65);
		v68 = (((base_on(&v66, (v28.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
		v70 = and_r(v64, splat(if ((v68 != 0u32)) { u32::MAX } else { 0 }));
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i6fd1dfaf56d6604d(cx, fp.wrapping_add(10240), v72[0], v72[1], a0, a1, a2[0], a2[1]);
			v77 = bsl_r(v72, ceq_r(v75, R([vdupq_n_u32(0); 2])), v70);
			v80 = v77;
			break 'b9;
		} else {
			v80 = v70;
			break 'b9;
		}
	}
	'b12: {
		v81 = v80;
		v82 = and_r(v2, v81);
		v83 = any(&v82);
		if v83 {
			{ let a = [(v18.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v82); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v89 = add_r(splat(v30 as u32), v31);
	v91 = add64(splat64(v18 as u64), cat_w(v89, R([vdupq_n_u32(0); 2])));
	v92 = v41;
	v93 = bic_r(v2, v92);
	stg_u32_o((0u64.wrapping_add((v18 as u64))) as *mut u8, v89, 1, v2, bsl_r(v93, splat(4294967295u32 as u32), v36));
	return ;
}

/// `runs_get`, called.
pub(super) unsafe extern "C" fn ie1691c7da75cbff1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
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

/// `ranged_get`, called.
pub(super) unsafe extern "C" fn ie1757ba664fc6cf5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v43: i64;
	let mut v45: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v94: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<2, 4>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = { let c0: R<4> = add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); i74f47aa062c12d2b(cx, fp.wrapping_add(3072), v58[0], v58[1], c0[0], c0[1], c0[2], c0[3], v53[0], v53[1]) };
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = { let c0: R<4> = add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); i74f47aa062c12d2b(cx, fp.wrapping_add(3072), v73[0], v73[1], c0[0], c0[1], c0[2], c0[3], v53[0], v53[1]) };
				v85 = { let c0: R<4> = add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))); i74f47aa062c12d2b(cx, fp.wrapping_add(3072), v73[0], v73[1], c0[0], c0[1], c0[2], c0[3], v53[0], v53[1]) };
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<2, 4>(cat_w(v88, R([vdupq_n_u32(0); 2]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = ib66299d08311ecdd(cx, fp.wrapping_add(0), v8[0], v8[1], v21, a1[0], a1[1], a2[0], a2[1]);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `wave_head_write_inner`, called.
pub(super) unsafe extern "C" fn ie17f9c28aa66b638(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v13: R<2>;
	let mut v43: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v117: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: u32;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u64;
	let mut v208: u64;
	let mut v212: u32;
	let mut v214: R<2>;
	let mut v216: u32;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v274: R<4>;
	let mut v292: R<2>;
	let mut v293: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v294: bool;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v435: u32;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v357: R<2>;
	let mut v358: u32;
	let mut v351: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v313: u32;
	let mut v316: R<4>;
	let mut v359: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v462: u32;
	let mut v463: u64;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v474: R<2>;
	let mut v480: R<2>;
	let mut v486: R<2>;
	let mut v492: R<2>;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v500: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v396: R<2>;
	let mut v397: u32;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: u64;
	let mut v520: R<2>;
	let mut v521: R<4>;
	let mut v523: R<4>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v383: R<4>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v361: R<2>;
	let mut v363: u32;
	let mut v365: R<4>;
	let mut v370: R<4>;
	let mut v371: i32;
	let mut v375: R<2>;
	let mut v398: bool;
	let mut v394: R<2>;
	let mut v534: R<2>;
	let mut v536: R<4>;
	let mut v541: R<2>;
	let mut v547: R<2>;
	let mut v564: R<2>;
	let mut v568: R<2>;
	let mut v569: R<4>;
	let mut v572: R<2>;
	let mut v573: u32;
	let mut v389: u32;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v552: u32;
	let mut v553: u64;
	let mut v554: R<4>;
	let mut v556: R<2>;
	let mut v574: bool;
	let mut v418: R<4>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v400: R<2>;
	let mut v403: R<4>;
	let mut v562: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v424: u32;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v593: u32;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v615: R<2>;
	let mut v617: R<4>;
	let mut v622: R<4>;
	let mut v623: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v629: u32;
	let mut v630: u64;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v646: u32;
	let mut v647: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v651: u32;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (fp as u64).wrapping_add(7936);
	v78 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(32768), v13[0], v13[1]);
	v80 = (fp as u64).wrapping_add(49664);
	core::ptr::copy((v80 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = i21caf6f2fed31640(cx, fp.wrapping_add(32768), v13[0], v13[1], a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v87 = i7ae4700ab417ae6a(cx, fp.wrapping_add(32768), v13[0], v13[1], v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v104 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v105 = (v104 != 0u32);
			if v105 {
				v112 = v105;
				break 'b5;
			} else {
				v109 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v110 = (v109 != 0u32);
				v112 = v110;
				break 'b5;
			}
		}
		if v112 {
			return ;
		} else {
			v117 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(8u32) as u32), a28);
			v122 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v124 = cge_r(v117, splat(v122 as u32));
			v125 = and_r(v13, v124);
			v126 = bic_r(v13, v125);
			v127 = any(&v126);
			if v127 {
				v130 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v126[0], v126[1], v77, v130);
				v133 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v126[0], v126[1], v77, v133);
				v136 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v137 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v126[0], v126[1], v77, v136);
				v139 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v140 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v126[0], v126[1], v77, v139);
				v142 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v126[0], v126[1], v77, v142);
				v145 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v146 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v126[0], v126[1], v77, v145);
				v147 = v143.wrapping_add(324u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v152 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v148 as u32), v117), splat(3u32 as u32))));
				v155 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v126, v152), 1);
				v158 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v155.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v159 = and_r(v126, v158);
				v160 = orr_r(v125, v159);
				v161 = bic_r(v126, v160);
				v162 = any(&v161);
				if v162 {
					v165 = (((v94 as u64)) as *const u32).read_unaligned();
					v167 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v168 = ib6aca844873adcb3(cx, fp.wrapping_add(32768), v161[0], v161[1], v131, v140, v143, v117[0], v117[1], v165);
					v169 = i2b9902ac4de44808(cx, fp.wrapping_add(32768), v161[0], v161[1], v131, v140, v143, v117[0], v117[1], v165, v167);
					v170 = cne_r(v169, splat(4294967295u32 as u32));
					v172 = and_r(v170, cne_r(v169, splat(4294967294u32 as u32)));
					v174 = and_r(v172, cne_r(v169, splat(4294967293u32 as u32)));
					v178 = ceq_r(and_r(v174, cne_r(v169, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v179 = and_r(v161, v178);
					v180 = orr_r(v160, v179);
					v181 = bic_r(v161, v180);
					v182 = any(&v181);
					if v182 {
						'b18: {
							v185 = (((v147 as u64)) as *const u32).read_unaligned();
							v189 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v185 as u32), v117), splat(0u32 as u32))));
							v192 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v181, v189), 1);
							v193 = ibabb753c96cf243a(cx, fp.wrapping_add(32768), v181[0], v181[1], v131, v192[0], v192[1], v165);
							v194 = and_r(v155, splat(268435455u32 as u32));
							v195 = add_r(v193, splat(8u32 as u32));
							v198 = ldg_u32_o((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v181, v195), 1);
							v199 = (fp as u64).wrapping_add(23552);
							v200 = v91.wrapping_add(56u64);
							v201 = (((v200 as u64)) as *const u32).read_unaligned();
							v202 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v181[0], v181[1], v77, v201);
							v203 = v91.wrapping_add(60u64);
							v204 = (((v203 as u64)) as *const u32).read_unaligned();
							v205 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v181[0], v181[1], v77, v204);
							v206 = (fp as u64).wrapping_add(25088);
							i93a820c1c2c08525(cx, fp.wrapping_add(32768), v181[0], v181[1], v91, v202, v205, 5u32, v167, 2u32);
							v208 = (fp as u64).wrapping_add(35840);
							core::ptr::copy((v208 as u64) as *const u8, (v206 as u64) as *mut u8, 48);
							core::ptr::copy((v208 as u64) as *const u8, (v199 as u64) as *mut u8, 48);
							v212 = (((v206.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							v214 = add_r(splat(v167.wrapping_mul(8u32) as u32), v169);
							v216 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v219 = add_r(add_r(splat(v216 as u32), mul_r(splat(128u32 as u32), v214)), splat(8u32 as u32));
							v222 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v181, v219), 1);
							v223 = cne_r(v222, splat(0u32 as u32));
							v224 = ia980e08fc7c4d2d8(cx, fp.wrapping_add(32768), v181[0], v181[1], v131, v140, v143, v117[0], v117[1], v165);
							v226 = cne_r(v224, splat(4294967295u32 as u32));
							v227 = and_r(v181, v226);
							v228 = any(&v227);
							if v228 {
								v231 = ie479d306d9d9ac61(cx, fp.wrapping_add(32768), v227[0], v227[1], v77, v131, v134, v137, v140, v199, v143, v146, v117[0], v117[1], v165, v167);
								v233 = ceq_r(v231, splat(4294967295u32 as u32));
								v234 = and_r(v227, v233);
								v235 = orr_r(v180, v234);
								v236 = bic_r(v227, v235);
								v237 = any(&v236);
								if v237 {
									'b24: {
										v244 = mul_r(splat(4u32 as u32), v231);
										v247 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(2u32 as u32))));
										v250 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v247), 1);
										v251 = cat_w(v250, R([vdupq_n_u32(0); 2]));
										v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(1u32 as u32))));
										v257 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v254), 1);
										v260 = add64(v251, sx64(v257));
										v261 = cne_r(v194, splat(268435455u32 as u32));
										v264 = and_r(v261, cne_r(v194, splat(268435454u32 as u32)));
										v265 = and_r(v236, v264);
										v266 = any(&v265);
										if v266 {
											v269 = add_r(splat(5u32 as u32), v169);
											v273 = ldg_u32_o((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v265, v269), 4);
											v274 = i5d43ccd5fd22b4ad(cx, fp.wrapping_add(32768), v265[0], v265[1], v77, v273[0], v273[1]);
											(v292, v293) = (v265, 0u32);
											'l23: loop {
												'b35: {
													v294 = any(&v292);
													if v294 {
														v302 = clt_r(splat(v293 as u32), v198);
														v303 = and_r(v292, v302);
														v304 = any(&v303);
														if v304 {
															v307 = i102d6cf0f393d666(cx, fp.wrapping_add(32768), v303[0], v303[1], v77, v131, v134, v137, v140, v199, v143, v117[0], v117[1], v193[0], v193[1], v293);
															{ let c0: R<2> = splat(v293 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(32768), v303[0], v303[1], v274[0], v274[1], v274[2], v274[3], v194[0], v194[1], c0[0], c0[1], v307[0], v307[1], v307[2], v307[3]) };
															v309 = bic_r(v303, v235);
															v310 = any(&v309);
															if v310 {
																v313 = v293.wrapping_add(1u32);
																(v292, v293) = (v309, v313);
																continue 'l23;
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
												'b47: {
													v296 = bic_r(v265, v235);
													v297 = v223;
													v298 = and_r(v296, v297);
													v299 = any(&v298);
													if v299 {
														v316 = i985fab4c4ee7ca63(cx, fp.wrapping_add(32768), v298[0], v298[1], v77, v131, v140, v199, v143, v117[0], v117[1]);
														i728e0eb191f338b1(cx, fp.wrapping_add(32768), v298[0], v298[1], v274[0], v274[1], v274[2], v274[3], v194[0], v194[1], v198[0], v198[1], v316[0], v316[1], v316[2], v316[3]);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v321 = eq64(v251, splat64((0i64 as i64) as u64));
												v322 = bic_r(v296, v321);
												v324 = bsl_r(v322, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v326 = lda_u64_o(add64(v274, splat64(600u64 as u64)), v296);
												v331 = add64(v274, add64(v326, cat_w(mul_r(splat(4u32 as u32), v194), R([vdupq_n_u32(0); 2]))));
												v332 = v324;
												sta_u32_o(v331, v296, v332);
												i75dcb19c6ce1271f(cx, fp.wrapping_add(34304), v296[0], v296[1], v274[0], v274[1], v274[2], v274[3], v194[0], v194[1], v332[0], v332[1]);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v279 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(3u32 as u32))));
									v282 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v279), 1);
									v283 = eq64(v251, v260);
									v286 = orr_r(v283, ceq_r(v282, splat(268435455u32 as u32)));
									v287 = and_r(v236, v286);
									v288 = orr_r(v235, v287);
									v289 = bic_r(v236, v288);
									v290 = any(&v289);
									if v290 {
										'b44: {
											v336 = i4d791bb03f56b37a(cx, fp.wrapping_add(32768), v289[0], v289[1], v131, v140, v143, v117[0], v117[1], v165);
											v337 = add_r(splat(5u32 as u32), v336);
											v341 = ldg_u32_o((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v289, v337), 4);
											v342 = i5d43ccd5fd22b4ad(cx, fp.wrapping_add(32768), v289[0], v289[1], v77, v341[0], v341[1]);
											v344 = lt64s(splat64((0i64 as i64) as u64), v251);
											v345 = and_r(v289, v344);
											v346 = any(&v345);
											if v346 {
												(v357, v358) = (v345, 0u32);
												'l43: loop {
													'b57: {
														v359 = any(&v357);
														if v359 {
															v378 = clt_r(splat(v358 as u32), v198);
															v379 = and_r(v357, v378);
															v380 = any(&v379);
															if v380 {
																v383 = i102d6cf0f393d666(cx, fp.wrapping_add(32768), v379[0], v379[1], v77, v131, v134, v137, v140, v199, v143, v117[0], v117[1], v193[0], v193[1], v358);
																{ let c0: R<2> = splat(v358 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(32768), v379[0], v379[1], v342[0], v342[1], v342[2], v342[3], v282[0], v282[1], c0[0], c0[1], v383[0], v383[1], v383[2], v383[3]) };
																v385 = bic_r(v379, v288);
																v386 = any(&v385);
																if v386 {
																	v389 = v358.wrapping_add(1u32);
																	(v357, v358) = (v385, v389);
																	continue 'l43;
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
													v361 = bic_r(v345, v288);
													i728e0eb191f338b1(cx, fp.wrapping_add(32768), v361[0], v361[1], v342[0], v342[1], v342[2], v342[3], v282[0], v282[1], v198[0], v198[1], v251[0], v251[1], v251[2], v251[3]);
													v363 = ((-1i64 as i32) as u32);
													v365 = lda_u64(add64(v342, splat64(600u64 as u64)), v361);
													v370 = add64(v342, add64(v365, cat_w(mul_r(splat(4u32 as u32), v282), R([vdupq_n_u32(0); 2]))));
													v371 = (v363 as i32);
													sta_u32_o(v370, v361, splat(v371 as u32));
													{ let c0: R<2> = splat(v371 as u32); i75dcb19c6ce1271f(cx, fp.wrapping_add(34304), v361[0], v361[1], v342[0], v342[1], v342[2], v342[3], v282[0], v282[1], c0[0], c0[1]) };
													v375 = bsl_r(v361, add_r(v282, splat(1u32 as u32)), v282);
													v351 = v375;
													break 'b44;
												}
											} else {
												v351 = v282;
												break 'b44;
											}
										}
										'b59: {
											v353 = lt64s(splat64((0i64 as i64) as u64), v260);
											v354 = and_r(v289, v353);
											v355 = any(&v354);
											if v355 {
												(v396, v397) = (v354, 0u32);
												'l58: loop {
													'b72: {
														v398 = any(&v396);
														if v398 {
															v413 = clt_r(splat(v397 as u32), v198);
															v414 = and_r(v396, v413);
															v415 = any(&v414);
															if v415 {
																v418 = i102d6cf0f393d666(cx, fp.wrapping_add(32768), v414[0], v414[1], v77, v131, v134, v137, v140, v199, v143, v117[0], v117[1], v193[0], v193[1], v397);
																{ let c0: R<2> = splat(v397 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(32768), v414[0], v414[1], v342[0], v342[1], v342[2], v342[3], v351[0], v351[1], c0[0], c0[1], v418[0], v418[1], v418[2], v418[3]) };
																v420 = bic_r(v414, v288);
																v421 = any(&v420);
																if v421 {
																	v424 = v397.wrapping_add(1u32);
																	(v396, v397) = (v420, v424);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v400 = bic_r(v354, v288);
													i728e0eb191f338b1(cx, fp.wrapping_add(32768), v400[0], v400[1], v342[0], v342[1], v342[2], v342[3], v351[0], v351[1], v198[0], v198[1], v260[0], v260[1], v260[2], v260[3]);
													v403 = lda_u64(add64(v342, splat64(600u64 as u64)), v400);
													sta_u32_o(add64(v342, add64(v403, cat_w(mul_r(splat(4u32 as u32), v351), R([vdupq_n_u32(0); 2])))), v400, splat((1i64 as i32) as u32));
													{ let c0: R<2> = splat((1i64 as i32) as u32); i75dcb19c6ce1271f(cx, fp.wrapping_add(34304), v400[0], v400[1], v342[0], v342[1], v342[2], v342[3], v351[0], v351[1], c0[0], c0[1]) };
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v394 = orr_r(v288, v289);
										v240 = v394;
										break 'b18;
									} else {
										v240 = v288;
										break 'b18;
									}
								} else {
									v240 = v235;
									break 'b18;
								}
							} else {
								v240 = v180;
								break 'b18;
							}
						}
						v241 = bic_r(v181, v240);
						v242 = any(&v241);
						if v242 {
							v428 = ceq_r(v194, splat(268435455u32 as u32));
							v429 = and_r(v241, v428);
							v430 = orr_r(v240, v429);
							v431 = bic_r(v241, v430);
							v432 = any(&v431);
							if v432 {
								'b38: {
									v435 = (((v147 as u64)) as *const u32).read_unaligned();
									v439 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v435 as u32), v117), splat(2u32 as u32))));
									v442 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v431, v439), 1);
									v444 = v442;
									v446 = and_r(v223, splat(if ((v212 != 0u32)) { u32::MAX } else { 0 }));
									v447 = v446;
									v448 = and_r(v431, v447);
									v449 = any(&v448);
									if v449 {
										v452 = fla((fp as u64).wrapping_add(27392), 128);
										v453 = ie6aa48e1d48bd65d(cx, fp.wrapping_add(32768), v448[0], v448[1], v77, v131, v134, v137, v140, v199, v143, v117[0], v117[1], v193[0], v193[1], v452[0], v452[1], v452[2], v452[3]);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v456 = v444;
									v458 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v459 = and_r(v431, v458);
									v460 = any(&v459);
									if v460 {
										'b60: {
											v462 = (((v200 as u64)) as *const u32).read_unaligned();
											v463 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v459[0], v459[1], v77, v462);
											v464 = icde733ae52d585cc(cx, fp.wrapping_add(32768), v459[0], v459[1], v77, v131, v134, v137, v140, v199, v143, v117[0], v117[1], v193[0], v193[1], v168[0], v168[1]);
											v465 = mul_r(splat(8u32 as u32), v194);
											v468 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v468, 1, v459, v168);
											v474 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v474, 1, v459, v464);
											v480 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v480, 1, v459, splat(0u32 as u32));
											v486 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v486, 1, v459, splat(268435455u32 as u32));
											v492 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(4u32 as u32))));
											v494 = add64(splat64(v463 as u64), cat_w(v492, R([vdupq_n_u32(0); 2])));
											v495 = and_r(v459, v447);
											v496 = bic_r(v459, v447);
											v497 = any(&v495);
											if v497 {
												v504 = mul_r(splat(8u32 as u32), v168);
												v507 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(2u32 as u32))));
												v510 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v495, v507), 1);
												v513 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(1u32 as u32))));
												v516 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v495, v513), 1);
												v517 = sub_r(v516, splat(1u32 as u32));
												v518 = (fp as u64).wrapping_add(32768);
												core::ptr::copy((v77 as u64) as *const u8, (v518 as u64) as *mut u8, 176);
												v520 = ie0a70b306cbc19e1(cx, fp.wrapping_add(42496), v495[0], v495[1], v518, v510[0], v510[1], v464[0], v464[1]);
												v521 = fla((fp as u64).wrapping_add(39168), 80);
												i203b8aaa65fa6a26(cx, fp.wrapping_add(42496), v495[0], v495[1], v518, v520[0], v520[1]);
												v523 = fla((fp as u64).wrapping_add(51200), 80);
												cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v495, 80);
												v525 = ia3cb574f3a84b9d7(cx, fp.wrapping_add(42496), v495[0], v495[1], v521[0], v521[1], v521[2], v521[3], v464[0], v464[1], v517[0], v517[1]);
												v526 = lo::<2, 4>(v525);
												v529 = v526;
												break 'b60;
											} else {
												v529 = splat(v43 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v492, 1, v459, bsl_r(v496, splat(0u32 as u32), v529));
											v534 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(5u32 as u32))));
											v536 = add64(splat64(v463 as u64), cat_w(v534, R([vdupq_n_u32(0); 2])));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v534, 1, v459, bsl_r(v496, splat(0u32 as u32), splat(1u32 as u32)));
											v541 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v541, 1, v459, splat(0u32 as u32));
											v547 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v463 as u64))) as *mut u8, v547, 1, v459, splat(0u32 as u32));
											if v497 {
												v552 = (((v203 as u64)) as *const u32).read_unaligned();
												v553 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v495[0], v495[1], v77, v552);
												v554 = fla((fp as u64).wrapping_add(27392), 128);
												v556 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												{ let c0: R<2> = splat(if false { u32::MAX } else { 0 }); let c1: R<2> = orr_r(v556, add_r(v194, splat(1u32 as u32))); i6aaf954030e0bfce(cx, fp.wrapping_add(32768), v495[0], v495[1], v77, v140, v199, v553, v169[0], v169[1], v554[0], v554[1], v554[2], v554[3], v198[0], v198[1], c0[0], c0[1], c1[0], c1[1]) };
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v562 = orr_r(v430, v459);
										v500 = v562;
										break 'b54;
									} else {
										v500 = v430;
										break 'b54;
									}
								}
								v501 = bic_r(v431, v500);
								v502 = any(&v501);
								if v502 {
									v564 = add_r(splat(5u32 as u32), v169);
									v568 = ldg_u32_o((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v501, v564), 4);
									v569 = i5d43ccd5fd22b4ad(cx, fp.wrapping_add(32768), v501[0], v501[1], v77, v568[0], v568[1]);
									(v572, v573) = (v501, 0u32);
									'l69: loop {
										'b80: {
											v574 = any(&v572);
											if v574 {
												v582 = clt_r(splat(v573 as u32), v198);
												v583 = and_r(v572, v582);
												v584 = any(&v583);
												if v584 {
													v587 = i102d6cf0f393d666(cx, fp.wrapping_add(32768), v583[0], v583[1], v77, v131, v134, v137, v140, v199, v143, v117[0], v117[1], v193[0], v193[1], v573);
													{ let c0: R<2> = splat(v573 as u32); i728e0eb191f338b1(cx, fp.wrapping_add(32768), v583[0], v583[1], v569[0], v569[1], v569[2], v569[3], v194[0], v194[1], c0[0], c0[1], v587[0], v587[1], v587[2], v587[3]) };
													v589 = bic_r(v583, v500);
													v590 = any(&v589);
													if v590 {
														v593 = v573.wrapping_add(1u32);
														(v572, v573) = (v589, v593);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v576 = v223;
											v577 = and_r(v501, v576);
											v578 = bic_r(v501, v576);
											v579 = any(&v577);
											if v579 {
												v596 = i1e63d8694a25aab2(cx, fp.wrapping_add(32768), v577[0], v577[1], v131, v140, v143, v117[0], v117[1], v165, v167);
												v597 = i1a7e4eef7c852fe6(cx, fp.wrapping_add(32768), v577[0], v577[1], v77, v131, v134, v137, v140, v199, v143, v146, v117[0], v117[1], v193[0], v193[1], v596[0], v596[1], v165, v167);
												v600 = v597;
												break 'b85;
											} else {
												v600 = splat(v43 as u32);
												break 'b85;
											}
										}
										'b88: {
											v601 = bsl_r(v578, splat(4294967295u32 as u32), v600);
											if v579 {
												v606 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v601), splat(2u32 as u32))));
												v609 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v577, v606), 1);
												{ let c0: R<4> = cat_w(sub_r(splat(4294967295u32 as u32), v609), R([vdupq_n_u32(0); 2])); i728e0eb191f338b1(cx, fp.wrapping_add(32768), v577[0], v577[1], v569[0], v569[1], v569[2], v569[3], v194[0], v194[1], v198[0], v198[1], c0[0], c0[1], c0[2], c0[3]) };
												break 'b88;
											} else {
												break 'b88;
											}
										}
										'b91: {
											v615 = v456;
											v617 = lda_u64_o(add64(v569, splat64(600u64 as u64)), v501);
											v622 = add64(v569, add64(v617, cat_w(mul_r(splat(4u32 as u32), v194), R([vdupq_n_u32(0); 2]))));
											v623 = v615;
											sta_u32_o(v622, v501, v623);
											i75dcb19c6ce1271f(cx, fp.wrapping_add(34304), v501[0], v501[1], v569[0], v569[1], v569[2], v569[3], v194[0], v194[1], v623[0], v623[1]);
											v626 = and_r(v501, v447);
											v627 = any(&v626);
											if v627 {
												v629 = (((v203 as u64)) as *const u32).read_unaligned();
												v630 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v626[0], v626[1], v77, v629);
												v631 = fla((fp as u64).wrapping_add(27392), 128);
												v632 = icde733ae52d585cc(cx, fp.wrapping_add(32768), v626[0], v626[1], v77, v131, v134, v137, v140, v199, v143, v117[0], v117[1], v193[0], v193[1], v168[0], v168[1]);
												v633 = cne_r(v632, splat(4294967295u32 as u32));
												v634 = R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												{ let c0: R<2> = orr_r(v634, add_r(v194, splat(1u32 as u32))); i6aaf954030e0bfce(cx, fp.wrapping_add(32768), v626[0], v626[1], v77, v140, v199, v630, v169[0], v169[1], v631[0], v631[1], v631[2], v631[3], v198[0], v198[1], v633[0], v633[1], c0[0], c0[1]) };
												break 'b91;
											} else {
												break 'b91;
											}
										}
										v642 = and_r(v446, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v643 = and_r(v501, v642);
										v644 = any(&v643);
										if v644 {
											v646 = (((v203 as u64)) as *const u32).read_unaligned();
											v647 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v643[0], v643[1], v77, v646);
											v648 = (((v200 as u64)) as *const u32).read_unaligned();
											v649 = ie1a04c412fb097b9(cx, fp.wrapping_add(32768), v643[0], v643[1], v77, v648);
											v651 = (((v649.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											{ let c0: R<4> = splat64(v647 as u64); let c1: R<2> = splat(v651 as u32); iba5db3005e7b1cb4(cx, fp.wrapping_add(32768), v643[0], v643[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v169[0], v169[1], v569[0], v569[1], v569[2], v569[3], v194[0], v194[1]) };
											return ;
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

/// `blk`, called.
pub(super) unsafe extern "C" fn ie1a04c412fb097b9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v21: R<2>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i4a68305c56d001ea(cx, fp.wrapping_add(6656), v21[0], v21[1], v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `wave_semi_count_items_inner`, called.
pub(super) unsafe extern "C" fn ie1ca07387adf75c4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v7[0], v7[1]);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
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
								v119 = (words2(v118)[first(&v58) & 7] != 0);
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
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ie1a04c412fb097b9(cx, fp.wrapping_add(28672), v108[0], v108[1], v138, v141);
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
						v153 = (words2(v152)[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v84, v153);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `replace_group`, called.
pub(super) unsafe extern "C" fn ie1d3acb15bf29e33(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32, a6: u64, a7: u64) {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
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
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v79: bool;
	let mut v73: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v81: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v82: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v99: R<2>;
	let mut v102: u64;
	let mut v103: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v122: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v157: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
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
			v52 = ie6abcfe23180a6b3(cx, fp.wrapping_add(11776), v3[0], v3[1], a0, v28);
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
					v68 = { let c0: R<2> = splat(0u32 as u32); ia58a132bf0dd6098(cx, fp.wrapping_add(11776), v64[0], v64[1], a0, v28, v58[0], v58[1], a2, v25, v21, 0u64, c0[0], c0[1]) };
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
						v94 = { let c0: R<2> = splat(0u32 as u32); id73d1d70d347a1fd(cx, fp.wrapping_add(11776), v90[0], v90[1], a0, v28, a2, v77[0], v77[1], v25, v27, 0u64, c0[0], c0[1]) };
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
				v82 = iff6d1abd5b5387bc(cx, fp.wrapping_add(11776), v3[0], v3[1], v81[0], v81[1], a4[0], a4[1], a5, a6);
				v84 = ceq_r(a4, splat(0u32 as u32));
				v85 = and_r(v3, v84);
				v86 = any(&v85);
				if v86 {
					v102 = a7.wrapping_add(0u64);
					v103 = i4302870f757a2200(cx, fp.wrapping_add(11776), v85[0], v85[1], a3, v82);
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
								v127 = i407aca21efba5a5b(cx, fp.wrapping_add(11776), v118[0], v118[1], a0, v28, v115[0], v115[1], a2, v25, v21, 0u64, 0u32);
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
							v133 = fla((fp as u64).wrapping_add(10496), 8);
							v134 = fla((fp as u64).wrapping_add(10752), 8);
							i2b9c99b53d268848(cx, fp.wrapping_add(11776), v3[0], v3[1], v132[0], v132[1], a4[0], a4[1], a5, a6);
							v136 = fla((fp as u64).wrapping_add(14848), 8);
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(14848), &v3, 8);
							v139 = cne_r(v132, splat(0u32 as u32));
							v142 = and_r(v139, splat(if ((v109 != 4294967295u32)) { u32::MAX } else { 0 }));
							v143 = and_r(v3, v142);
							v144 = any(&v143);
							if v144 {
								v146 = add_r(splat(v109 as u32), v114);
								v147 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v149 = { let c0: R<2> = add_r(v146, v147); ia58a132bf0dd6098(cx, fp.wrapping_add(11776), v143[0], v143[1], a0, v28, v115[0], v115[1], a2, v25, v21, a3, c0[0], c0[1]) };
								break 'b47;
							} else {
								break 'b47;
							}
						}
						v152 = fla((fp as u64).wrapping_add(10500), 8);
						v153 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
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
							v177 = if1092cb867080c22(cx, fp.wrapping_add(11776), v171[0], v171[1], a0, v28, a2, v168[0], v168[1], v25, v27, 0u64, 0u32);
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
						v183 = fla((fp as u64).wrapping_add(10496), 8);
						v184 = fla((fp as u64).wrapping_add(10752), 8);
						i2b9c99b53d268848(cx, fp.wrapping_add(11776), v3[0], v3[1], v182[0], v182[1], a4[0], a4[1], a5, a6);
						v186 = fla((fp as u64).wrapping_add(14848), 8);
						cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(14848), &v3, 8);
						cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(14848), &v3, 8);
						v189 = cne_r(v182, splat(0u32 as u32));
						v192 = and_r(v189, splat(if ((v109 != 4294967295u32)) { u32::MAX } else { 0 }));
						v193 = and_r(v3, v192);
						v194 = any(&v193);
						if v194 {
							v196 = add_r(splat(v109 as u32), v167);
							v197 = ld_u32(((fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
							v199 = { let c0: R<2> = add_r(v196, v197); id73d1d70d347a1fd(cx, fp.wrapping_add(11776), v193[0], v193[1], a0, v28, a2, v168[0], v168[1], v25, v27, a3, c0[0], c0[1]) };
							break 'b55;
						} else {
							break 'b55;
						}
					}
					v202 = fla((fp as u64).wrapping_add(10500), 8);
					v203 = ld_u32(((fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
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

/// `wave_source_write_inner`, called.
pub(super) unsafe extern "C" fn ie1ec98745d4d9a98(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: R<2>;
	v10 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(25088), v10[0], v10[1]);
	v62 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v10[0], v10[1], a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v10[0], v10[1], v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = (fp as u64).wrapping_add(19712);
			v98 = v73.wrapping_add(24u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v10[0], v10[1], v59, v99);
			v102 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v103 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v10[0], v10[1], v59, v102);
			v105 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (fp as u64).wrapping_add(21248);
			i93a820c1c2c08525(cx, fp.wrapping_add(25088), v10[0], v10[1], v73, v100, v103, 8u32, v105, v107);
			v110 = (fp as u64).wrapping_add(28160);
			core::ptr::copy((v110 as u64) as *const u8, (v97 as u64) as *mut u8, 48);
			v115 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v120 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v10, v122);
			v124 = bic_r(v10, v123);
			v125 = any(&v124);
			if v125 {
				v128 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v59, v128);
				v131 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v132 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v59, v131);
				v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v115), splat(3u32 as u32))));
				v141 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v124, v138), 1);
				v142 = (((v76 as u64)) as *const u32).read_unaligned();
				v145 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
				v146 = and_r(v124, v145);
				v147 = orr_r(v123, v146);
				v148 = bic_r(v124, v147);
				v149 = any(&v148);
				if v149 {
					v152 = v73.wrapping_add(20u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v148[0], v148[1], v59, v153);
					v155 = ibbb3d4af87395426(cx, fp.wrapping_add(25088), v148[0], v148[1], v129, v154, v132, v115[0], v115[1], v142, 1u32);
					v157 = ceq_r(v155, splat(4294967295u32 as u32));
					v158 = and_r(v148, v157);
					v159 = orr_r(v147, v158);
					v160 = bic_r(v148, v159);
					v161 = any(&v160);
					if v161 {
						'b16: {
							v164 = ic47bb35bfddba300(cx, fp.wrapping_add(25088), v160[0], v160[1], v129, v132, v115[0], v115[1], v142);
							v165 = v164;
							v166 = and_r(v160, v165);
							v167 = bic_r(v160, v165);
							v168 = any(&v166);
							if v168 {
								v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v173 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v172);
								v175 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v176 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v175);
								v177 = (((v152 as u64)) as *const u32).read_unaligned();
								v178 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v177);
								v179 = (((v98 as u64)) as *const u32).read_unaligned();
								v180 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v179);
								v182 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v182);
								v185 = { let c0: R<2> = and_r(v141, splat(268435455u32 as u32)); i883546beba4de125(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v129, v173, v176, v178, v180, v97, v132, v115[0], v115[1], v155[0], v155[1], 1u32, v183, c0[0], c0[1]) };
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v188 = any(&v167);
						if v188 {
							v191 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v192 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v191);
							v194 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v195 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v194);
							v196 = (((v152 as u64)) as *const u32).read_unaligned();
							v197 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v196);
							v198 = (((v98 as u64)) as *const u32).read_unaligned();
							v199 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v198);
							v201 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v201);
							v204 = { let c0: R<2> = and_r(v141, splat(268435455u32 as u32)); i883546beba4de125(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v129, v192, v195, v197, v199, v97, v132, v115[0], v115[1], v155[0], v155[1], 1u32, v202, c0[0], c0[1]) };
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
		}
	}
}

/// `consolidate_enc_items_inner`, called.
pub(super) unsafe extern "C" fn ie254363211394b5f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = if804760a135f1aef(cx, fp.wrapping_add(20480), v110[0], v110[1], v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v86, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `enc_sampled`, called.
pub(super) unsafe extern "C" fn ie27e0dd7a25a29ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `sk_remove_rows`, called.
pub(super) unsafe extern "C" fn ie2a17cf8bfb61b0e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: i64;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i4ccc8b8c1759ac9f(cx, fp.wrapping_add(9728), v1[0], v1[1], a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = (((v16 as i64)) as u32);
			v19 = i345828020ffd6dfb(cx, fp.wrapping_add(17920), v1[0], v1[1], a1, a2, v18);
			v20 = (fp as u64).wrapping_add(14592);
			i3d45c4a6f9b2e87e(cx, fp.wrapping_add(17920), v1[0], v1[1], a1, v19);
			v22 = (fp as u64).wrapping_add(26624);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
			v24 = i7ad151c27a0e0679(cx, fp.wrapping_add(17920), v1[0], v1[1], v20, v18, a5);
			ifd15cc12dfa2af44(cx, fp.wrapping_add(8192), v1[0], v1[1], a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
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

/// `ic_lower_bound`, called.
pub(super) unsafe extern "C" fn ie2c6afcb8a5cf1f9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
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
				v23 = if0d2b15ff25703d7(cx, fp.wrapping_add(2048), v17[0], v17[1], a0, v22[0], v22[1]);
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

/// `ch_rules`, called.
pub(super) unsafe extern "C" fn ie2c6b9a1bf34344d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v7: bool;
	let mut v12: u32;
	let mut v10: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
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
			v17 = 0u32;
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
			v23 = ie6abcfe23180a6b3(cx, fp.wrapping_add(8192), v0[0], v0[1], a0, v22);
			v17 = v23;
			break 'b6;
		}
	}
	return v17;
}

/// `clif_col_at`, called.
pub(super) unsafe extern "C" fn ie2d8d4c339f8e521(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: u64;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(splat(a1 as u32), v57);
	return add_r(v58, mul_r(v51, splat(v18 as u32)));
}

/// `wv_owner`, called.
pub(super) unsafe extern "C" fn ie2ece1f065150f37(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `sk_page_remove`, called.
pub(super) unsafe extern "C" fn ie37e8da6ffd9c13a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: i64;
	let mut v19: i64;
	let mut v20: bool;
	let mut v22: bool;
	let mut v25: bool;
	let mut v27: bool;
	let mut v30: bool;
	let mut v32: u32;
	let mut v35: u32;
	let mut v39: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v68: u64;
	let mut v69: u64;
	'b3: {
		v4 = k;
		v16 = a0.wrapping_add(24u64);
		v17 = (((v16 as u64)) as *const i64).read_unaligned();
		v18 = a1.wrapping_sub(v17);
		v19 = (((v16 as u64)) as *const i64).read_unaligned();
		v20 = (a1 >= v19);
		if v20 {
			v22 = (v18 >= (0i64 as i64));
			v25 = v22;
			break 'b3;
		} else {
			v25 = v20;
			break 'b3;
		}
	}
	'b6: {
		if v25 {
			v27 = (v18 < (4096i64 as i64));
			v30 = v27;
			break 'b6;
		} else {
			v30 = v25;
			break 'b6;
		}
	}
	'b9: {
		if v30 {
			v32 = (v18 as u32);
			v35 = v32;
			break 'b9;
		} else {
			v35 = 4294967295u32;
			break 'b9;
		}
	}
	if ((v35 == 4294967295u32)) {
		return ;
	} else {
		'b14: {
			v39 = a0.wrapping_add(2384u64);
			v42 = v39.wrapping_add((((v35 as u64)).wrapping_mul(4u64)));
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (v43 as u64);
			if ((a2 < v44)) {
				v49 = a2;
				break 'b14;
			} else {
				v49 = v44;
				break 'b14;
			}
		}
		if ((v49 == 0u64)) {
			return ;
		} else {
			v53 = a0.wrapping_add(40u64);
			v55 = 2u64.wrapping_mul(v44).wrapping_mul(v49);
			v57 = v55.wrapping_sub(v49.wrapping_mul(v49));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned(v58.wrapping_sub(v57));
			v61 = (v49 as u32);
			v62 = (((v42 as u64)) as *const u32).read_unaligned();
			(((v42 as u64)) as *mut u32).write_unaligned(v62.wrapping_sub(v61));
			v65 = (((v42 as u64)) as *const u32).read_unaligned();
			if ((v65 == 0u32)) {
				v68 = a0.wrapping_add(32u64);
				v69 = (((v68 as u64)) as *const u64).read_unaligned();
				(((v68 as u64)) as *mut u64).write_unaligned(v69.wrapping_sub(1u64));
				return ;
			} else {
				return ;
			}
		}
	}
}

