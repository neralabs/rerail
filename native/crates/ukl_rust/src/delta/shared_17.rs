//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_enc_inner`, called.
pub(super) unsafe extern "C" fn i303764ae34a5fada(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	i871f2def329154fc(cx, fp.wrapping_add(56832), v5[0], v5[1]);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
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
				i80063350d093c5fb(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(76800), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 4);
				i680594ae854a1e67(cx, fp.wrapping_add(56832), v97[0], v97[1], v111, v107[0], v107[1]);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(59904), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v97[0], v97[1], v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 4);
				{ let c0: R<4> = splat64(v122 as u64); i94ab59ce08ed8976(cx, fp.wrapping_add(56832), v97[0], v97[1], c0[0], c0[1], c0[2], c0[3], v100[0], v100[1], v100[2], v100[3], v127[0], v127[1]) };
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(82944), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				{ let c0: R<4> = splat64(v118 as u64); iff2c902443ed2c46(cx, fp.wrapping_add(56832), v97[0], v97[1], v100[0], v100[1], v100[2], v100[3], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v119[0], v119[1], v119[2], v119[3]) };
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				i2928194c1357dad2(cx, fp.wrapping_add(56832), v97[0], v97[1], v133[0], v133[1], v133[2], v133[3], v88[0], v88[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ch_pattern_insert`, called.
pub(super) unsafe extern "C" fn i30819898acc6f0ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `delta_group_scan`, called.
pub(super) unsafe extern "C" fn i30c389d85dd841f2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v32: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = fla((fp as u64).wrapping_add(2560), 8);
					v25 = fla((fp as u64).wrapping_add(2816), 4);
					i3d4fd505a370fe8b(cx, fp.wrapping_add(3584), v0[0], v0[1], v23[0], v23[1], a3[0], a3[1], a4, a5);
					v27 = fla((fp as u64).wrapping_add(6656), 8);
					cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(6656), &v0, 8);
					v30 = any(&v16);
					if v30 {
						v36 = ld_u32(((fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words2(v19); stj_u32(v16, add_r(v12, v36), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v41 = fla((fp as u64).wrapping_add(2564), 8);
				v42 = ld_u32(((fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v43 = add_r(v12, v42);
				v44 = any(&v0);
				if v44 {
					v46 = v11.wrapping_add(a4);
					if v44 {
						if ((v46 < a2)) {
							(v11, v12) = (v46, v43);
							continue 'l3;
						} else {
							v32 = v43;
							break 'b4;
						}
					} else {
						v32 = v43;
						break 'b4;
					}
				} else {
					v32 = v43;
					break 'b4;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v32;
}

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe extern "C" fn i30e914c5c2792ffc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v65: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(14336);
		i5aa7c7ab235f9096(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true);
		v17 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		v21 = (((v15.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (fp as u64).wrapping_add(21248);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v24);
		v26 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v3[0], v3[1], v25, v21);
		v28 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v28 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v31 = (((v23 as u64)) as *const u32).read_unaligned();
		v32 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v31);
		v34 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v35 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v34);
		v36 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v41 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v3[0], v3[1], v35, v14, v40);
		v43 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v43 as u64) as *const u8, (v41 as u64) as *mut u8, 104);
		v46 = (((v41.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v48 = (((v41.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v41.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v52 = (((v36 as u64)) as *const u64).read_unaligned();
		v54 = (((v52.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			if ((v50 != 0u32)) {
				v65 = (((v46.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v60 = v65;
				break 'b3;
			} else {
				v60 = 0u32;
				break 'b3;
			}
		}
	}
	return v60;
}

/// `house_hash_items_inner`, called.
pub(super) unsafe extern "C" fn i316cdab2d58531b7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
								v142 = idf14b81db9d47c26(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `refs_header_items`'s chunk of every lane.
pub(super) unsafe fn i31ad06e579ad80f5(cx: Cx) {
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
	i3ea767df525d4af7(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `layer_of`, called.
pub(super) unsafe extern "C" fn i31b3a3c2fac97994(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v16: R<2>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	v16 = k;
	v37 = ifb64803d849ff25c(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, a1);
	v38 = i8de33ad058794304(cx, fp.wrapping_add(11264), v16[0], v16[1], a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = i326870e36746ae94(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = v77.wrapping_add(v86);
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = (fp as u64).wrapping_add(8704);
		(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v92);
		(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v93.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v93.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v93.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v87);
		(((v93.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v76);
		(((v93.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v89);
		(((v93.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v91);
		(((v93.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v93.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = i00cb61208b9ae335(cx, fp.wrapping_add(11264), v16[0], v16[1], v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = (fp as u64).wrapping_add(8704);
		(((v151.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v50);
		(((v151.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v54);
		(((v151.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v58);
		(((v151.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v150);
		(((v151.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v134);
		(((v151.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v62);
		(((v151.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v60);
		(((v151.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v135);
		(((v151.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v145);
		(((v151.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v151.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v151.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v151.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	}
}

/// `ch_arg`, called.
pub(super) unsafe extern "C" fn i321d68e2254a0fd1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 376);
			v22 = fla((fp as u64).wrapping_add(40192), 376);
			v23 = (fp as u64).wrapping_add(52224);
			ide174bd6a424e45a(cx, fp.wrapping_add(76800), v1[0], v1[1], a0, v17);
			v25 = (fp as u64).wrapping_add(94720);
			cpy(at((fp as u64).wrapping_add(40192), iota(0), 376), [(v25 as u64); 8], &v1, 376);
			v28 = fla((fp as u64).wrapping_add(40496), 376);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(40472), 376);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(40456), 376);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(40464), 376);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(64512), 4);
			v38 = fla((fp as u64).wrapping_add(20224), 4);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(40192), &v1, 376);
			v41 = i710c7231335bdb43(cx, fp.wrapping_add(33280), v1[0], v1[1], v21[0], v21[1], v21[2], v21[3]);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = { let c0: R<2> = splat(v17 as u32); let c1: R<2> = splat(2u32 as u32); icbbcf51a01f2d7f4(cx, fp.wrapping_add(33280), v58[0], v58[1], a0, c0[0], c0[1], v46[0], v46[1], c1[0], c1[1]) };
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = { let c0: R<2> = splat(v17 as u32); let c1: R<2> = splat(3u32 as u32); icbbcf51a01f2d7f4(cx, fp.wrapping_add(33280), v65[0], v65[1], a0, c0[0], c0[1], v46[0], v46[1], c1[0], c1[1]) };
									v71 = bsl_r(v65, eq64(v69, a4), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = { let c0: R<2> = splat(v17 as u32); let c1: R<2> = splat(4u32 as u32); icbbcf51a01f2d7f4(cx, fp.wrapping_add(33280), v76[0], v76[1], a0, c0[0], c0[1], v46[0], v46[1], c1[0], c1[1]) };
									v81 = bsl_r(v76, eq64(v79, a5), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = { let c0: R<2> = splat(v17 as u32); let c1: R<2> = splat(5u32 as u32); icbbcf51a01f2d7f4(cx, fp.wrapping_add(33280), v86[0], v86[1], a0, c0[0], c0[1], v46[0], v46[1], c1[0], c1[1]) };
									v91 = bsl_r(v86, (lo::<2, 4>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = i710c7231335bdb43(cx, fp.wrapping_add(33280), v97[0], v97[1], v21[0], v21[1], v21[2], v21[3]);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `merge_place`'s chunk of every lane.
pub(super) unsafe fn i322340a5fd9a438a(cx: Cx) {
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
	i757e0e5adacad413(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `delta_start`, called.
pub(super) unsafe extern "C" fn i326870e36746ae94(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: R<2>;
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
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v17, v18, v19, v20) = (a1, 0u32, v10, v14);
			'l3: loop {
				'b7: {
					v21 = ifb64803d849ff25c(cx, fp.wrapping_add(7168), v6[0], v6[1], a0, v17);
					v23 = (((v21.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
					if ((!((v23 == 810440018u32)))) {
						v35 = i00cb61208b9ae335(cx, fp.wrapping_add(7168), v6[0], v6[1], v21);
						v36 = v18.wrapping_add(v35);
						v37 = orr_r(v19, v6);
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
							(v45, v46, v47, v48) = (v19, v68, v55, v20);
							break 'b7;
						} else {
							(v45, v46, v47, v48) = (v19, 4294967295u32, v55, v20);
							break 'b7;
						}
					}
				}
				v49 = bic_r(v6, v45);
				v50 = any(&v49);
				if v50 {
					if ((v46 != 4294967295u32)) {
						(v17, v18, v19, v20) = (v46, v47, v45, v48);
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
			(v27, v28, v29) = (v10, 0u32, v14);
			break 'b4;
		}
	}
	v30 = bic_r(v6, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `wv_map_set`, called.
pub(super) unsafe extern "C" fn i32784f5438c0d16b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64_o(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32_o(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i80e85392a2f2b15c(cx, fp.wrapping_add(11264), v2[0], v2[1], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1]);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let mut b = bits(&v45); let mut o = [0; 8]; if b != 0 { let a = l64(v43);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i06e81bccd14ae511(cx, fp.wrapping_add(11264), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a4[0], a4[1], v50[0], v50[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1]);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let mut b = bits(&v68); if b != 0 { let a = l64(v43); let xs = words2(a8);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed); } } }
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
					continue 'l1;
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

/// `rg_bounds`, called.
pub(super) unsafe extern "C" fn i331bfd2829035d06(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: i64;
	let mut v25: i64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: bool;
	let mut v64: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: bool;
	let mut v102: bool;
	v1 = k;
	v13 = (l64(a3)[first(&v1) & 7] as u64);
	v15 = eq64(a3, splat64(v13 as u64));
	v16 = bic_r(v1, v15);
	v17 = (l64(a4)[first(&v1) & 7] as u64);
	v19 = eq64(a4, splat64(v17 as u64));
	v20 = bic_r(v1, v19);
	v21 = orr_r(v16, v20);
	v22 = any(&v21);
	if v22 {
		'b7: {
			v24 = (9223372036854775808u64 as i64);
			v25 = (9223372036854775807u64 as i64);
			v26 = a1;
			v27 = bic_r(v1, v26);
			v29 = ceq_r(a0, splat(2u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a0, splat(3u32 as u32));
			v33 = bic_r(v30, v32);
			v35 = ceq_r(a0, splat(4u32 as u32));
			v36 = bic_r(v33, v35);
			v40 = bsl_r(v27, bsl_r(v30, bsl_r(v33, bsl_r(v36, splat(3u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), splat(4u32 as u32)), a0);
			sta_u64(a3, v1, splat64(v24 as u64));
			sta_u64(a4, v1, splat64(v25 as u64));
			v44 = ceq_r(v40, splat(2u32 as u32));
			v45 = and_r(v1, v44);
			v46 = bic_r(v1, v44);
			v47 = any(&v45);
			if v47 {
				'b8: {
					v52 = eq64(a2, splat64(v24 as u64));
					v53 = and_r(v45, v52);
					v54 = bic_r(v45, v52);
					v55 = any(&v53);
					if v55 {
						sta_u64(a3, v53, splat64(v25 as u64));
						sta_u64(a4, v53, splat64(v24 as u64));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				v64 = any(&v54);
				if v64 {
					sta_u64(a4, v54, sub64(a2, splat64((1i64 as i64) as u64)));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		v58 = any(&v46);
		if v58 {
			'b15: {
				v71 = ceq_r(v40, splat(3u32 as u32));
				v72 = and_r(v46, v71);
				v73 = bic_r(v46, v71);
				v74 = any(&v72);
				if v74 {
					sta_u64(a4, v72, a2);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v80 = any(&v73);
			if v80 {
				'b22: {
					v83 = ceq_r(v40, splat(4u32 as u32));
					v84 = and_r(v73, v83);
					v85 = bic_r(v73, v83);
					v86 = any(&v84);
					if v86 {
						'b23: {
							v90 = eq64(a2, splat64(v25 as u64));
							v91 = and_r(v84, v90);
							v92 = bic_r(v84, v90);
							v93 = any(&v91);
							if v93 {
								sta_u64(a3, v91, splat64(v25 as u64));
								sta_u64(a4, v91, splat64(v24 as u64));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						v102 = any(&v92);
						if v102 {
							sta_u64(a3, v92, add64(a2, splat64((1i64 as i64) as u64)));
							break 'b22;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v96 = any(&v85);
				if v96 {
					sta_u64(a3, v85, a2);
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
		i46a3400bf9d26942(cx, fp.wrapping_add(0), v1[0], v1[1], a0[0], a0[1], a1[0], a1[1], a2[0], a2[1], a2[2], a2[3], v13, v17);
		return ;
	}
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe extern "C" fn i3342fbe71700e6ad(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `keys_of`, called.
pub(super) unsafe extern "C" fn i335b8ffbb0f1ac2c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v4: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v34: R<2>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v71: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v76: bool;
	let mut v129: bool;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v166: R<2>;
	let mut v167: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v78: R<2>;
	let mut v118: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v168: bool;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v156: R<4>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v115: u32;
	let mut v163: u32;
	let mut v179: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v170: R<4>;
	let mut v221: R<2>;
	let mut v222: u32;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v223: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v218: u32;
	let mut v245: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v236: R<4>;
	let mut v254: R<4>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v272: u32;
	v4 = k;
	v19 = fla((fp as u64).wrapping_add(6912), 216);
	stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
	v21 = add64(a0, splat64(184u64 as u64));
	v22 = lda_u64(v21, v4);
	v24 = lda_u32_o(add64(v22, splat64(0u64 as u64)), v4);
	v25 = lda_u64(v21, v4);
	v27 = lda_u32_o(add64(v25, splat64(24u64 as u64)), v4);
	(v29, v30, v31) = (v4, 0u32, splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v43 = clt_r(splat(v30 as u32), v27);
				v44 = and_r(v29, v43);
				v45 = any(&v44);
				if v45 {
					'b12: {
						v48 = lda_u64(v21, v44);
						v53 = lda_u32(add64(v48, splat64(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64)) as u64)), v44);
						v55 = cne_r(v53, splat(8u32 as u32));
						v56 = and_r(v44, v55);
						v57 = bic_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							v61 = lda_u64(v21, v57);
							v62 = add64(v19, splat64(56u64 as u64));
							v63 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
							v67 = { let c0: R<4> = add64(v62, mul64(cat_w(v63, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))); i3672689afc6cc853(cx, fp.wrapping_add(23040), v57[0], v57[1], v61[0], v61[1], v61[2], v61[3], v30, c0[0], c0[1], c0[2], c0[3]) };
							v68 = ceq_r(v67, v24);
							(v73, v74, v75) = (v57, 0u32, v68);
							'l11: loop {
								'b24: {
									v76 = any(&v73);
									if v76 {
										v98 = and_r(clt_r(splat(v74 as u32), v67), v75);
										v99 = and_r(v73, v98);
										v100 = any(&v99);
										if v100 {
											v103 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
											v106 = add64(v62, mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
											v110 = lda_u32(add64(v106, splat64((((v74 as u64)).wrapping_mul(4u64)) as u64)), v99);
											v112 = bsl_r(v99, ceq_r(v110, splat(v74 as u32)), v75);
											if v100 {
												v115 = v74.wrapping_add(1u32);
												(v73, v74, v75) = (v99, v115, v112);
												continue 'l11;
											} else {
												v78 = v112;
												break 'b24;
											}
										} else {
											v78 = v75;
											break 'b24;
										}
									} else {
										v78 = v75;
										break 'b24;
									}
								}
								v80 = bsl_r(v57, orr_r(v31, v78), v31);
								v81 = add64(v19, splat64(36u64 as u64));
								v82 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v81, mul64(cat_w(v82, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v57, splat(8u32 as u32));
								v87 = add64(v19, splat64(16u64 as u64));
								v88 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								stj_u32(v57, add_r(v88, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
								sta_u32(add64(v87, mul64(cat_w(v88, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v57, v67);
								v71 = v80;
								break 'b12;
							}
						} else {
							v71 = v31;
							break 'b12;
						}
					}
					if v45 {
						v118 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v44, v118, v71);
						continue 'l1;
					} else {
						v34 = v71;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		'b14: {
			v35 = cle_r(v24, splat(8u32 as u32));
			v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 2])));
			v39 = and_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v127, v128) = (v39, 0u32);
				'l13: loop {
					'b27: {
						v129 = any(&v127);
						if v129 {
							v147 = clt_r(splat(v128 as u32), v24);
							v148 = and_r(v127, v147);
							v149 = any(&v148);
							if v149 {
								v152 = add64(v19, splat64(56u64 as u64));
								v153 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v156 = add64(v152, mul64(cat_w(v153, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								sta_u32(add64(v156, splat64((((v128 as u64)).wrapping_mul(4u64)) as u64)), v148, splat(v128 as u32));
								if v149 {
									v163 = v128.wrapping_add(1u32);
									(v127, v128) = (v148, v163);
									continue 'l13;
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
					v131 = add64(v19, splat64(36u64 as u64));
					v132 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					sta_u32_o(add64(v131, mul64(cat_w(v132, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v39, splat(8u32 as u32));
					v137 = add64(v19, splat64(16u64 as u64));
					v138 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					stj_u32(v39, add_r(v138, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
					sta_u32_o(add64(v137, mul64(cat_w(v138, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v39, v24);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v123 = fla((fp as u64).wrapping_add(6916), 216);
		v124 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
		stj_u32(v4, v124, |j| (((fp as u64).wrapping_add(6916)).wrapping_add(j as u64 * 216)) as *mut u8);
		(v166, v167) = (v4, 0u32);
		'l21: loop {
			'b36: {
				v168 = any(&v166);
				if v168 {
					v174 = clt_r(splat(v167 as u32), v27);
					v175 = and_r(v166, v174);
					v176 = any(&v175);
					if v176 {
						'b40: {
							v179 = lda_u64(v21, v175);
							v184 = lda_u32(add64(v179, splat64(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64)) as u64)), v175);
							v187 = ceq_r(and_r(v184, splat(1u32 as u32)), splat(0u32 as u32));
							v188 = and_r(v175, v187);
							v189 = bic_r(v175, v188);
							v190 = any(&v189);
							if v190 {
								v193 = add64(v19, splat64(36u64 as u64));
								v194 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v193, mul64(cat_w(v194, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v189, v184);
								v199 = add64(v19, splat64(16u64 as u64));
								v200 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v203 = add64(v199, mul64(cat_w(v200, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
								v204 = lda_u64(v21, v189);
								v205 = add64(v19, splat64(56u64 as u64));
								v206 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v210 = { let c0: R<4> = add64(v205, mul64(cat_w(v206, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))); i3672689afc6cc853(cx, fp.wrapping_add(23040), v189[0], v189[1], v204[0], v204[1], v204[2], v204[3], v167, c0[0], c0[1], c0[2], c0[3]) };
								sta_u32(v203, v189, v210);
								v212 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								stj_u32(v189, add_r(v212, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v176 {
							v218 = v167.wrapping_add(1u32);
							(v166, v167) = (v175, v218);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v170 = fla((fp as u64).wrapping_add(6924), 216);
			stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 216)) as *mut u8);
			(v221, v222) = (v4, 0u32);
			'l39: loop {
				'b47: {
					v223 = any(&v221);
					if v223 {
						v240 = clt_r(splat(v222 as u32), v27);
						v241 = and_r(v221, v240);
						v242 = any(&v241);
						if v242 {
							'b50: {
								v245 = lda_u64(v21, v241);
								v247 = lda_u32(add64(v245, splat64(12u64 as u64)), v241);
								v248 = cne_r(v247, splat(0u32 as u32));
								v249 = v248;
								v250 = and_r(v241, v249);
								v251 = any(&v250);
								if v251 {
									v254 = lda_u64(v21, v250);
									v259 = lda_u32(add64(v254, splat64(((64u32.wrapping_add(v222.wrapping_mul(16u32)) as u64)) as u64)), v250);
									v261 = bsl_r(v250, ceq_r(v259, splat(32u32 as u32)), v248);
									v264 = v261;
									break 'b50;
								} else {
									v264 = v248;
									break 'b50;
								}
							}
							v265 = v264;
							v266 = bic_r(v241, v265);
							v267 = bsl_r(v266, splat(0u32 as u32), splat(1u32 as u32));
							v268 = ld_u32(((fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
							stj_u32(v241, add_r(v268, v267), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 216)) as *mut u8);
							if v242 {
								v272 = v222.wrapping_add(1u32);
								(v221, v222) = (v241, v272);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v225 = fla((fp as u64).wrapping_add(6920), 216);
				v226 = ld_u32(((fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
				v227 = lda_u64(v21, v4);
				v229 = lda_u32_o(add64(v227, splat64(12u64 as u64)), v4);
				v231 = ceq_r(v229, splat(3u32 as u32));
				v232 = bic_r(v4, v231);
				stj_u32(v4, add_r(v226, bsl_r(v232, splat(0u32 as u32), v24)), |j| (((fp as u64).wrapping_add(6920)).wrapping_add(j as u64 * 216)) as *mut u8);
				v236 = fla((fp as u64).wrapping_add(15872), 216);
				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(6912), &v4, 216);
				return ;
			}
		}
	}
}

/// `consolidate_open_inner`, called.
pub(super) unsafe extern "C" fn i33d99fd1e0c24dfd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v82: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v122: R<2>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: bool;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: bool;
	let mut v211: bool;
	let mut v208: u32;
	let mut v209: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v221: u32;
	let mut v222: bool;
	let mut v229: bool;
	let mut v226: u32;
	let mut v227: bool;
	let mut v232: R<4>;
	let mut v234: R<4>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(14336);
	i871f2def329154fc(cx, fp.wrapping_add(77312), v7[0], v7[1]);
	v59 = (fp as u64).wrapping_add(94208);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(77312), v7[0], v7[1], a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(77312), v7[0], v7[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words2(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b16: {
				v125 = fla((fp as u64).wrapping_add(20992), 216);
				v126 = fla((fp as u64).wrapping_add(27904), 216);
				i80063350d093c5fb(cx, fp.wrapping_add(77312), v7[0], v7[1], v56, v70, v73, true);
				v128 = fla((fp as u64).wrapping_add(97280), 216);
				cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(97280), &v7, 216);
				cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(97280), &v7, 216);
				v132 = ld_u64(((fp as u64).wrapping_add(27904).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = fla((fp as u64).wrapping_add(34816), 64);
				v136 = v70.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ifb64803d849ff25c(cx, fp.wrapping_add(77312), v7[0], v7[1], v56, v137);
				v139 = fla((fp as u64).wrapping_add(36864), 4);
				i680594ae854a1e67(cx, fp.wrapping_add(77312), v7[0], v7[1], v138, v134[0], v134[1]);
				v141 = fla((fp as u64).wrapping_add(80384), 64);
				cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(80384), &v7, 64);
				v144 = (((v136 as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(77312), v7[0], v7[1], v56, v144);
				ice7084d4ed77026a(cx, fp.wrapping_add(77312), v7[0], v7[1], v135[0], v135[1], v135[2], v135[3], a30[0], a30[1], a31, a27);
				v147 = cne_r(a30, splat(0u32 as u32));
				v148 = v147;
				v149 = bic_r(v7, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v149, 64);
					v154 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					v155 = (((fp as u64).wrapping_add(77312).wrapping_add(first(&v149) as u64 * 64)) as *const u64).read_unaligned();
					v157 = (((v155.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = bsl_r(v149, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), v147);
					v162 = v159;
					break 'b16;
				} else {
					v162 = v147;
					break 'b16;
				}
			}
			v163 = v162;
			v164 = and_r(v7, v163);
			v165 = bic_r(v7, v164);
			v166 = any(&v165);
			if v166 {
				v169 = (((v70.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = ifb64803d849ff25c(cx, fp.wrapping_add(77312), v165[0], v165[1], v56, v169);
				v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v173 = v145.wrapping_add(432u64);
				v174 = (((fp as u64).wrapping_add(27904).wrapping_add(192u64).wrapping_add(first(&v165) as u64 * 216)) as *const u64).read_unaligned();
				v175 = ib64a6b5b809728c1(cx, fp.wrapping_add(77312), v165[0], v165[1], v174, v170, v172, v173);
				if ((!v175)) {
					v179 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v165, 64);
					v181 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					{ let mut b = bits(&v165); if b != 0 { let a = l64(add64(v181, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					return ;
				} else {
					if v166 {
						'b25: {
							v186 = fla((fp as u64).wrapping_add(39168), 104);
							v188 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = ifb64803d849ff25c(cx, fp.wrapping_add(77312), v165[0], v165[1], v56, v188);
							v190 = fla((fp as u64).wrapping_add(77312), 64);
							cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v165, 64);
							v192 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
							v194 = lda_u32_o(add64(v192, splat64(4u64 as u64)), v165);
							v195 = fla((fp as u64).wrapping_add(42496), 4);
							{ let c0: R<4> = splat64(v189 as u64); i94ab59ce08ed8976(cx, fp.wrapping_add(77312), v165[0], v165[1], c0[0], c0[1], c0[2], c0[3], v125[0], v125[1], v125[2], v125[3], v194[0], v194[1]) };
							v197 = fla((fp as u64).wrapping_add(103424), 104);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(103424), &v165, 104);
							i58f305b7c0063cab(cx, fp.wrapping_add(77312), v165[0], v165[1], v125[0], v125[1], v125[2], v125[3], v135[0], v135[1], v135[2], v135[3], v145, v186[0], v186[1], v186[2], v186[3], 3u32, v81);
							v201 = v81.wrapping_add(360u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = (v202 != 0u32);
							if v203 {
								v211 = v203;
								break 'b25;
							} else {
								v208 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v209 = (v208 != 0u32);
								v211 = v209;
								break 'b25;
							}
						}
						'b28: {
							if ((!v211)) {
								v214 = fla((fp as u64).wrapping_add(45824), 480);
								{ let c0: R<4> = splat64(v145 as u64); i66716f8ba72dd0a1(cx, fp.wrapping_add(77312), v165[0], v165[1], v125[0], v125[1], v125[2], v125[3], c0[0], c0[1], c0[2], c0[3]) };
								v216 = fla((fp as u64).wrapping_add(114688), 480);
								cpyb((fp as u64).wrapping_add(45824), (fp as u64).wrapping_add(114688), &v165, 480);
								ib77e6e84ad9a0359(cx, fp.wrapping_add(77312), v165[0], v165[1], v145, v214[0], v214[1], v214[2], v214[3], v81);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v221 = (((v201 as u64)) as *const u32).read_unaligned();
							v222 = (v221 != 0u32);
							if v222 {
								v229 = v222;
								break 'b31;
							} else {
								v226 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v227 = (v226 != 0u32);
								v229 = v227;
								break 'b31;
							}
						}
						if ((!v229)) {
							v232 = fla((fp as u64).wrapping_add(61184), 480);
							{ let c0: R<4> = splat64(v145 as u64); i66716f8ba72dd0a1(cx, fp.wrapping_add(77312), v165[0], v165[1], v125[0], v125[1], v125[2], v125[3], c0[0], c0[1], c0[2], c0[3]) };
							v234 = fla((fp as u64).wrapping_add(114688), 480);
							cpyb((fp as u64).wrapping_add(61184), (fp as u64).wrapping_add(114688), &v165, 480);
							iecbd5baf2a95419a(cx, fp.wrapping_add(77312), v165[0], v165[1], v125[0], v125[1], v125[2], v125[3], v145, v232[0], v232[1], v232[2], v232[3], v81);
							return ;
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

/// `ch_part_sizes`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i33e221d104b468dc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8: u64, a9: u64, a10: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v3: R<2>;
	let mut v221: R<4>;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v53: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v54: bool;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v101: bool;
	let mut v186: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v219: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v144: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	'b3: {
		v3 = k;
		v221 = fla((fp as u64).wrapping_add(0), 4);
		v222 = (fp as u64).wrapping_add(0);
		v223 = a8.wrapping_sub(v222);
		v224 = add64(v221, splat64(v223 as u64));
		v225 = fla((fp as u64).wrapping_add(0), 4);
		v226 = (fp as u64).wrapping_add(0);
		v227 = a9.wrapping_sub(v226);
		v228 = add64(v225, splat64(v227 as u64));
		v229 = fla((fp as u64).wrapping_add(0), 4);
		v230 = (fp as u64).wrapping_add(0);
		v231 = a10.wrapping_sub(v230);
		v232 = add64(v229, splat64(v231 as u64));
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v29 = fla((fp as u64).wrapping_add(9728), 376);
		v30 = fla((fp as u64).wrapping_add(21760), 376);
		v31 = (l64(a0)[first(&v3) & 7] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			i8f5c1ba62443df2b(cx, fp.wrapping_add(36352), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3]);
			v38 = fla((fp as u64).wrapping_add(55808), 376);
			cpyb((fp as u64).wrapping_add(21760), (fp as u64).wrapping_add(55808), &v3, 376);
			break 'b3;
		} else {
			i9205b2264aae6bef(cx, fp.wrapping_add(36352), v3[0], v3[1], v31, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3]);
			v42 = fla((fp as u64).wrapping_add(55808), 376);
			cpyb((fp as u64).wrapping_add(21760), (fp as u64).wrapping_add(55808), &v3, 376);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(21760), &v3, 376);
	v46 = i710c7231335bdb43(cx, fp.wrapping_add(36352), v3[0], v3[1], v29[0], v29[1], v29[2], v29[3]);
	(v48, v49, v50) = (v3, v46, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v51 = any(&v48);
			if v51 {
				v57 = cne_r(v49, splat(4294967295u32 as u32));
				v58 = and_r(v48, v57);
				v59 = any(&v58);
				if v59 {
					'b16: {
						v62 = { let c0: R<2> = splat(a4 as u32); ic9c26c068afe588c(cx, fp.wrapping_add(36352), v58[0], v58[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], a5[0], a5[1], v49[0], v49[1]) };
						v64 = ceq_r(v62, R([vdupq_n_u32(0); 2]));
						v65 = and_r(v58, v64);
						v66 = bic_r(v58, v65);
						v67 = any(&v66);
						if v67 {
							'b20: {
								v70 = add64(a0, splat64(180u64 as u64));
								v71 = lda_u32(v70, v66);
								v72 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(44032), v66[0], v66[1], a0[0], a0[1], a0[2], a0[3], v71[0], v71[1], v49[0], v49[1], c0[0], c0[1]) };
								v73 = lda_u32(v70, v66);
								v74 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(44032), v66[0], v66[1], a0[0], a0[1], a0[2], a0[3], v73[0], v73[1], v49[0], v49[1], c0[0], c0[1]) };
								v75 = lda_u32(v70, v66);
								v76 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(36352), v66[0], v66[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1], v49[0], v49[1], c0[0], c0[1]) };
								v77 = lda_u32(v70, v66);
								v78 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(36352), v66[0], v66[1], a0[0], a0[1], a0[2], a0[3], v77[0], v77[1], v49[0], v49[1], c0[0], c0[1]) };
								v79 = iaaab526e5e579023(cx, fp.wrapping_add(36352), v66[0], v66[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v72[0], v72[1], v72[2], v72[3], v74[0], v74[1], v74[2], v74[3]);
								v81 = bsl_r(v66, add_r(v50, splat(1u32 as u32)), v50);
								v83 = lda_u32(add64(a1, splat64(432u64 as u64)), v66);
								v86 = eq64(v76, cat_w(v83, R([vdupq_n_u32(0); 2])));
								v87 = and_r(v66, v86);
								v88 = bic_r(v66, v86);
								v89 = any(&v87);
								if v89 {
									'b25: {
										v94 = ib336a8272e78a90d(cx, fp.wrapping_add(36352), v87[0], v87[1], a1[0], a1[1], a1[2], a1[3], a6[0], a6[1], a7[0], a7[1], v72[0], v72[1], v72[2], v72[3]);
										v96 = ceq_r(v94, splat(4294967295u32 as u32));
										v97 = bic_r(v87, v96);
										v98 = any(&v97);
										if v98 {
											v106 = lda_u32(add64(a1, cat_w(add_r(v94, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v97);
											v107 = bsl_r(v97, v106, splat(0u32 as u32));
											v110 = v107;
											break 'b25;
										} else {
											v110 = splat(0u32 as u32);
											break 'b25;
										}
									}
									v111 = add_r(v110, splat(1u32 as u32));
									v112 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v112, v111); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v87, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v115 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v115, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v87, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v118 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v118, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v87, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b20;
								} else {
									break 'b20;
								}
							}
							v101 = any(&v88);
							if v101 {
								'b33: {
									v123 = lda_u32(add64(a1, splat64(428u64 as u64)), v88);
									v126 = eq64(v76, cat_w(v123, R([vdupq_n_u32(0); 2])));
									v127 = and_r(v88, v126);
									v128 = bic_r(v88, v126);
									v129 = any(&v127);
									if v129 {
										'b34: {
											v133 = ceq_r(v79, splat(0u32 as u32));
											v134 = bic_r(v127, v133);
											v137 = { let c0: R<2> = bsl_r(v134, sub_r(v79, splat(1u32 as u32)), splat(0u32 as u32)); i09ff125e40cbf617(cx, fp.wrapping_add(36352), v127[0], v127[1], a1[0], a1[1], a1[2], a1[3], v78[0], v78[1], v78[2], v78[3], c0[0], c0[1]) };
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = bic_r(v127, v139);
											v141 = any(&v140);
											if v141 {
												v146 = i61d647fc037bc757(cx, fp.wrapping_add(36352), v140[0], v140[1], a1[0], a1[1], a1[2], a1[3], v137[0], v137[1]);
												v147 = bsl_r(v140, v146, v79);
												v150 = v147;
												break 'b34;
											} else {
												v150 = v79;
												break 'b34;
											}
										}
										v152 = cgt_r(v150, v79);
										v153 = bic_r(v127, v152);
										v154 = bsl_r(v153, v79, v150);
										v155 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let v = add_r(v155, v154); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v127, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b33;
									} else {
										break 'b33;
									}
								}
								v144 = any(&v128);
								if v144 {
									v159 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v159, v79); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v128, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v163 = lda_u32(add64(a1, splat64(424u64 as u64)), v128);
									v166 = ne64(v76, cat_w(v163, R([vdupq_n_u32(0); 2])));
									v167 = and_r(v128, v166);
									v168 = any(&v167);
									if v168 {
										v171 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let v = add_r(v171, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v167, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v174 = i6e568d29ed083069(cx, fp.wrapping_add(36352), v167[0], v167[1], a1[0], a1[1], a1[2], a1[3], v78[0], v78[1], v78[2], v78[3], v79[0], v79[1]);
										v176 = ceq_r(v174, splat(4294967295u32 as u32));
										v177 = and_r(v167, v176);
										v178 = any(&v177);
										if v178 {
											v181 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											{ let v = add_r(v181, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v177, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v92 = v81;
											break 'b16;
										} else {
											v92 = v81;
											break 'b16;
										}
									} else {
										v92 = v81;
										break 'b16;
									}
								} else {
									v92 = v81;
									break 'b16;
								}
							} else {
								v92 = v81;
								break 'b16;
							}
						} else {
							v92 = v50;
							break 'b16;
						}
					}
					if v59 {
						v186 = i710c7231335bdb43(cx, fp.wrapping_add(36352), v58[0], v58[1], v29[0], v29[1], v29[2], v29[3]);
						(v48, v49, v50) = (v58, v186, v92);
						continue 'l4;
					} else {
						v53 = v92;
						break 'b9;
					}
				} else {
					v53 = v50;
					break 'b9;
				}
			} else {
				v53 = v50;
				break 'b9;
			}
		}
		'b17: {
			v54 = (a4 == 2u32);
			if v54 {
				v192 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v193 = cne_r(v192, splat(0u32 as u32));
				v196 = v193;
				break 'b17;
			} else {
				v196 = splat(if v54 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b28: {
			v197 = v196;
			v198 = and_r(v3, v197);
			v199 = any(&v198);
			if v199 {
				v202 = bsl_r(v198, add_r(v53, splat(1u32 as u32)), v53);
				v206 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v198);
				v207 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v206.0[r]); r += 1; } R(_o) };
				v208 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v208, v207); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v223 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v211 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v211, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v227 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v214 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v214, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v198, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v231 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v219 = v202;
				break 'b28;
			} else {
				v219 = v53;
				break 'b28;
			}
		}
		return v219;
	}
}

/// `consolidate_sort_items`'s chunk of every lane.
pub(super) unsafe fn i3459b9546d621fbc(cx: Cx) {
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
	if0d0c5a16c0fa1fa(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `delta_guard`'s chunk of every lane.
pub(super) unsafe fn i347f44782410b222(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	iab282289a2346f01(cx, fp.wrapping_add(8192), v1[0], v1[1], v61[0], v61[1]);
	return;
}

/// `wave_join_write`'s chunk of every lane.
pub(super) unsafe fn i348c6d6f4497cc72(cx: Cx) {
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
	i036ac1e942fb82b4(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `text_utf8`, called.
pub(super) unsafe extern "C" fn i3491e5962a2801ae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32, a1: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `clif_f16_first_child`, called.
pub(super) unsafe extern "C" fn i34d51e030958f722(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = id1a837e201567824(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `enc_dict_limit`, called.
pub(super) unsafe extern "C" fn i34e18368437e55cc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `clif_f17_size`, called.
pub(super) unsafe extern "C" fn i3532373df5913c75(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	v1 = k;
	v8 = i427126a955b2d47f(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3);
	v10 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = icaea6506b5569b56(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

