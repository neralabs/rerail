//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_encplan_inner`, called.
pub(super) unsafe extern "C" fn i0003a26e7ab92b3a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56832), v5[0], v5[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v5[0], v5[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v5[0], v5[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(76800);
					i0cabbe0a0052c585(cx, fp.wrapping_add(56832), v105[0], v105[1], v48, v63, v66, true, v109.wrapping_sub(v110));
					v114 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v115 = v63.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v48, v116);
					v118 = (fp as u64).wrapping_add(33792);
					v119 = (fp as u64).wrapping_add(59904);
					i155a4e818b410361(cx, fp.wrapping_add(56832), v105[0], v105[1], v117, v114, v118.wrapping_sub(v119));
					v122 = (((v115 as u64)) as *const u32).read_unaligned();
					v123 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v48, v122);
					v125 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v126 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v48, v125);
					v127 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v118 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
					v129 = (((v127 as u64)) as *const u64).read_unaligned();
					v131 = (((v129.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = (fp as u64).wrapping_add(38144);
					v133 = (fp as u64).wrapping_add(82944);
					i31c641512b205662(cx, fp.wrapping_add(56832), v105[0], v105[1], v126, v109, v131, v132.wrapping_sub(v133));
					v136 = (fp as u64).wrapping_add(44800);
					v137 = (fp as u64).wrapping_add(89088);
					i72f1fecc74ee210f(cx, fp.wrapping_add(56832), v105[0], v105[1], v109, v118, v123, v132, v136.wrapping_sub(v137));
					id601b10ebaf4732f(cx, fp.wrapping_add(56832), v105[0], v105[1], v136, v123, v74);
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

/// `ch_arity`, called.
pub(super) unsafe extern "C" fn i00085b317f54736b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: i64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v28: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v28 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 368);
			v18 = (fp as u64).wrapping_add(19968);
			v19 = (fp as u64).wrapping_add(63488);
			i59f2bef32370ed7f(cx, fp.wrapping_add(32768), v0[0], v0[1], a0, v13, 0u32, a1, 1u32, a2, v18.wrapping_sub(v19));
			v22 = fla((fp as u64).wrapping_add(19968), 368);
			v23 = (l64(v22)[first(&v0) & 7] as u64);
			core::ptr::copy((v23 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 368), [(v18 as u64); 8], &v0, 368);
			v26 = i691e8341fed40b62(cx, fp.wrapping_add(32768), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3]);
			(v30, v31, v32) = (v0, v26, splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v30);
				if v33 {
					v36 = cne_r(v31, splat(4294967295u32 as u32));
					v37 = and_r(v30, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(2u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(32768), v37[0], v37[1], a0, c0[0], c0[1], v31[0], v31[1], c1[0], c1[1]) };
							v42 = eq64(v41, a3);
							v43 = v42;
							v44 = and_r(v37, v43);
							v45 = any(&v44);
							if v45 {
								v48 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(3u32 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(32768), v44[0], v44[1], a0, c0[0], c0[1], v31[0], v31[1], c1[0], c1[1]) };
								v50 = bsl_r(v44, eq64(v48, a4), v42);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v42;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = and_r(v37, v54);
						v57 = bsl_r(v55, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v59 = i691e8341fed40b62(cx, fp.wrapping_add(32768), v37[0], v37[1], v17[0], v17[1], v17[2], v17[3]);
							(v30, v31, v32) = (v37, v59, v57);
							continue 'l4;
						} else {
							v28 = v57;
							break 'b3;
						}
					} else {
						v28 = v32;
						break 'b3;
					}
				} else {
					v28 = v32;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `rl_col`, called.
pub(super) unsafe extern "C" fn i006b6e91f672e4f0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `semi_change_clear_items`'s chunk of every lane.
pub(super) unsafe fn i009229b07cd57d05(cx: Cx) {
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
	ic18b2175d659dfb3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `names_of`, called.
pub(super) unsafe extern "C" fn i009fcabf599fca30(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v62: R<2>;
	'b3: {
		v0 = k;
		v9 = ief1c5a36befb01a3(cx, fp.wrapping_add(6656), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
		v10 = and_r(v9, splat(65535u32 as u32));
		v11 = fla((fp as u64).wrapping_add(768), 56);
		v12 = fla((fp as u64).wrapping_add(2560), 24);
		v13 = (l64(a0)[first(&v0) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (fp as u64).wrapping_add(2560);
			v20 = (fp as u64).wrapping_add(7168);
			i71afb4d6125be18b(cx, fp.wrapping_add(5632), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v19.wrapping_sub(v20));
			break 'b3;
		} else {
			v24 = (fp as u64).wrapping_add(2560);
			v25 = (fp as u64).wrapping_add(7168);
			i9295e4efa6bc433f(cx, fp.wrapping_add(5632), v0[0], v0[1], v13, a1[0], a1[1], v24.wrapping_sub(v25));
			break 'b3;
		}
	}
	'b8: {
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v30 = fla((fp as u64).wrapping_add(817), 56);
		v31 = ceq_r(v10, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v31, ceq_r(v10, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(816), 56);
		v36 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = cge_r(v10, splat(51u32 as u32));
				v42 = v41;
				v43 = and_r(v38, v42);
				v44 = any(&v43);
				if v44 {
					v57 = ic24d4403516396fb(cx, fp.wrapping_add(5632), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
					v58 = bsl_r(v43, v57, v41);
					v61 = v58;
					break 'b9;
				} else {
					v61 = v41;
					break 'b9;
				}
			}
			v62 = bsl_r(v38, v61, v36);
			v47 = v62;
			break 'b8;
		} else {
			v47 = v36;
			break 'b8;
		}
	}
	stj_u8(v0, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v49 = fla((fp as u64).wrapping_add(818), 56);
	v51 = { let c0: R<4> = add64(v11, splat64(24u64 as u64)); iaaef324989394b6e(cx, fp.wrapping_add(5632), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1], c0[2], c0[3]) };
	stj_u8(v0, and_r(v51, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v53 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `i128_sub`, called.
pub(super) unsafe extern "C" fn i00a3331591095c34(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v0: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	v0 = k;
	v8 = lda_u64(a0, v0);
	v9 = lda_u64(a1, v0);
	v10 = sub64(v8, v9);
	v12 = lda_u64(add64(a0, splat64(8u64 as u64)), v0);
	v13 = v12;
	v15 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
	v17 = sub64(v13, v15);
	v18 = lda_u64(a0, v0);
	v19 = lda_u64(a1, v0);
	v21 = lt64(v18, v19);
	v22 = bic_r(v0, v21);
	v26 = sub64(v17, cat_w(bsl_r(v22, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
	v27 = fla((fp as u64).wrapping_add(1536), 16);
	v28 = add64(splat64(a2 as u64), v27);
	stj_u64(v0, v10, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v0, v26, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	return ;
}

/// `layer_end`, called.
pub(super) unsafe extern "C" fn i00cb61208b9ae335(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = idba2a47d9283e500(cx, fp.wrapping_add(1536), v6[0], v6[1], v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `layer_entry`, called.
pub(super) unsafe extern "C" fn i00d608c2da3e21ef(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v18: i64;
	let mut v20: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v33: R<4>;
	let mut v31: u64;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v3);
			v15 = lda_u64(a0, v3);
			v18 = (((112u32 & ((!7u32)))) as i64);
			v20 = lda_u32_o(add64(v15, splat64(112u64 as u64)), v3);
			v26 = add64(v14, cat_w((lo::<2, 4>(add64(splat64(v18 as u64), mul64(sx64(v20), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v29 = add64(v26, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
			v33 = v29;
			break 'b3;
		} else {
			v31 = i55f2b49d0a64fd3f(cx, fp.wrapping_add(0), v3[0], v3[1], v8, a1);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `cand_key`, called.
pub(super) unsafe extern "C" fn i0102444ab43b953c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<4>;
	let mut v8: u32;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v35 = fla((fp as u64).wrapping_add(0), 4);
		v36 = (fp as u64).wrapping_add(0);
		v38 = add64(v35, splat64(a5.wrapping_sub(v36) as u64));
		v8 = 0u32;
		v12 = lda_u32_o(add64(a1, splat64(16u64 as u64)), v0);
		v14 = clt_r(a4, v12);
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = i5cf0b6c93b937904(cx, fp.wrapping_add(8192), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1]);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ifc1c3ec5931450ff(cx, fp.wrapping_add(8192), v26[0], v26[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3, v23[0], v23[1], a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `probe_of_key`, called.
pub(super) unsafe extern "C" fn i0104f211d56c47e0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v17: R<4>;
	let mut v30: u64;
	let mut v35: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v38: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v25 = clt_r(splat(v13 as u32), a4);
				v26 = and_r(v12, v25);
				v27 = any(&v26);
				if v27 {
					v30 = (v13 as u64);
					v35 = bsl_w(v26, orr_r(v14, splat64(v30.wrapping_shl(((4u32.wrapping_mul(v13) as u64)) as u32) as u64)), v14);
					if v27 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v26, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		'b11: {
			v18 = (l64(a0)[first(&v1) & 7] as u64);
			v20 = eq64(a0, splat64(v18 as u64));
			v21 = bic_r(v1, v20);
			v22 = any(&v21);
			if v22 {
				v41 = (fp as u64).wrapping_add(37632);
				v42 = (fp as u64).wrapping_add(91136);
				i5530031b11d6037d(cx, fp.wrapping_add(73216), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v41.wrapping_sub(v42));
				break 'b11;
			} else {
				v46 = (fp as u64).wrapping_add(37632);
				v47 = (fp as u64).wrapping_add(91136);
				i36ab32d4124624fa(cx, fp.wrapping_add(73216), v1[0], v1[1], v18, a1[0], a1[1], v46.wrapping_sub(v47));
				break 'b11;
			}
		}
		v51 = fla((fp as u64).wrapping_add(37936), 368);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
		v53 = fla((fp as u64).wrapping_add(37808), 368);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(37808)).wrapping_add(j as u64 * 368)) as *mut u8);
		v55 = fla((fp as u64).wrapping_add(37928), 368);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(37928)).wrapping_add(j as u64 * 368)) as *mut u8);
		v57 = fla((fp as u64).wrapping_add(37912), 368);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
		v59 = fla((fp as u64).wrapping_add(37920), 368);
		stj_u64(v1, v17, |j| (((fp as u64).wrapping_add(37920)).wrapping_add(j as u64 * 368)) as *mut u8);
		v61 = fla((fp as u64).wrapping_add(37632), 368);
		v62 = fla((fp as u64).wrapping_add(61440), 4);
		v64 = fla((fp as u64).wrapping_add(6912), 4);
		v66 = fla((fp as u64).wrapping_add(18944), 368);
		cpyb((fp as u64).wrapping_add(18944).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(37632), &v1, 368);
		return ;
	}
}

/// `order_open_inner`, called.
pub(super) unsafe extern "C" fn i015e035fc593f607(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v156: u64;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v192: u32;
	v5 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(51712);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(34816), v5[0], v5[1], v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v5) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = i21caf6f2fed31640(cx, fp.wrapping_add(34816), v5[0], v5[1], a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i7ae4700ab417ae6a(cx, fp.wrapping_add(34816), v5[0], v5[1], v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v52) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				v107 = (fp as u64).wrapping_add(19968);
				v108 = (fp as u64).wrapping_add(49152);
				v109 = v107.wrapping_sub(v108);
				i99639a8533b20622(cx, fp.wrapping_add(34816), v104[0], v104[1], v54, v69, v72, v109);
				v112 = (((v69.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v113 = ifb64803d849ff25c(cx, fp.wrapping_add(34816), v104[0], v104[1], v54, v112);
				v114 = fla((fp as u64).wrapping_add(20100), 144);
				v115 = ld_u32(((fp as u64).wrapping_add(20100)) as *const u8, iota(0), 144);
				v116 = fla((fp as u64).wrapping_add(20076), 144);
				v117 = ld_u32(((fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
				v119 = add_r(v115, mul_r(splat(4u32 as u32), v117));
				v120 = i93ef9db115f65b45(cx, fp.wrapping_add(34816), v104[0], v104[1], v113);
				v123 = { let c0: R<4> = cat_w(add_r(v119, splat(v120 as u32)), R([vdupq_n_u32(0); 2])); idb7e7f4cebd769e7(cx, fp.wrapping_add(34816), v104[0], v104[1], v80, 1u32, c0[0], c0[1], c0[2], c0[3]) };
				v125 = ceq_r(v123, R([vdupq_n_u32(0); 2]));
				v126 = and_r(v104, v125);
				v127 = orr_r(v103, v126);
				v128 = bic_r(v104, v127);
				v129 = any(&v128);
				if v129 {
					'b15: {
						i7b9c3e459c494c42(cx, fp.wrapping_add(34816), v128[0], v128[1], v113);
						i99639a8533b20622(cx, fp.wrapping_add(34816), v128[0], v128[1], v54, v69, v72, v109);
						v134 = fla((fp as u64).wrapping_add(20084), 144);
						v135 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
						v137 = add64(splat64(v113 as u64), cat_w(v135, R([vdupq_n_u32(0); 2])));
						v138 = fla((fp as u64).wrapping_add(20072), 144);
						v139 = ld_u32(((fp as u64).wrapping_add(20072)) as *const u8, iota(0), 144);
						stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v135, 1, v128, v139);
						v141 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
						v142 = add_r(v141, splat(4u32 as u32));
						v144 = add64(splat64(v113 as u64), cat_w(v142, R([vdupq_n_u32(0); 2])));
						v145 = fla((fp as u64).wrapping_add(20064), 144);
						v146 = ld_u32(((fp as u64).wrapping_add(20064)) as *const u8, iota(0), 144);
						stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v142, 1, v128, v146);
						if v129 {
							v150 = 0u32;
							'l14: loop {
								v151 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
								v154 = add64(add64(splat64(v113 as u64), cat_w(v151, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
								v156 = (2u32.wrapping_mul(v150) as u64);
								v157 = add64(v154, splat64(v156 as u64));
								v158 = fla((fp as u64).wrapping_add(19968), 144);
								v159 = add64(v158, splat64(80u64 as u64));
								v161 = ((v150 as u64)).wrapping_mul(4u64);
								v163 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(80u64).wrapping_add((v161 as u64))) as *const u8, iota(0), 144);
								{ let i = words2(v151); stj_u16(v128, and_r(v163, splat(0xffff)), |j| ((0u64.wrapping_add((v113 as u64)).wrapping_add(8u64).wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v129 {
									v192 = v150.wrapping_add(1u32);
									if v129 {
										if ((v192 < 4u32)) {
											v150 = v192;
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
					v167 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v168 = add_r(v167, splat(24u32 as u32));
					v170 = add64(splat64(v113 as u64), cat_w(v168, R([vdupq_n_u32(0); 2])));
					v171 = ld_u32(((fp as u64).wrapping_add(20076)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v168, 1, v128, v171);
					v173 = ld_u32(((fp as u64).wrapping_add(20084)) as *const u8, iota(0), 144);
					v174 = add_r(v173, splat(28u32 as u32));
					v176 = add64(splat64(v113 as u64), cat_w(v174, R([vdupq_n_u32(0); 2])));
					v177 = fla((fp as u64).wrapping_add(20080), 144);
					v178 = ld_u32(((fp as u64).wrapping_add(20080)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v174, 1, v128, v178);
					v180 = fla((fp as u64).wrapping_add(20096), 144);
					v181 = ld_u32(((fp as u64).wrapping_add(20096)) as *const u8, iota(0), 144);
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v181, 1, v128, splat(64u32 as u32));
					v185 = add_r(v181, splat(4u32 as u32));
					stg_u32_o((0u64.wrapping_add((v113 as u64))) as *mut u8, v185, 1, v128, splat(0u32 as u32));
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

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn i01cb46412d3f191d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v36[0], v36[1], a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `po_group_walk`, called.
pub(super) unsafe extern "C" fn i01d04b0c2ad6fedb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v248: u64;
	let mut v38: R<4>;
	let mut v249: u64;
	let mut v40: R<4>;
	let mut v42: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v60: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v244: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v246: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v221: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v118: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v196: R<4>;
	let mut v250: u64;
	let mut v198: R<4>;
	let mut v251: u64;
	let mut v200: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: u32;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i467e05364fbc6ba1(cx, fp.wrapping_add(14848), v4[0], v4[1], a0, a1, a2);
		v19 = i3b137c61f327234b(cx, fp.wrapping_add(14848), v4[0], v4[1], a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, splat64(1u64.wrapping_shl(((a2 as u64)) as u32) as u64));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((fp as u64).wrapping_add(11264), 4);
								v248 = (fp as u64).wrapping_add(11264);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v22, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v38 = fla((fp as u64).wrapping_add(11520), 4);
								v249 = (fp as u64).wrapping_add(11520);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v22, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v40 = fla((fp as u64).wrapping_add(11776), 4);
								stj_u32(v22, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11776)).wrapping_add(j as u64 * 4)) as *mut u8);
								v42 = (v32 == a2);
								if v42 {
									v60 = splat(if v42 { u32::MAX } else { 0 });
									break 'b16;
								} else {
									v54 = (v32 as u64);
									v58 = bsl_r(v22, ne64(and_r(shr64(a3, (v54 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if v42 { u32::MAX } else { 0 }));
									v60 = v58;
									break 'b16;
								}
							}
							'b20: {
								v61 = v60;
								v62 = bic_r(v22, v61);
								v63 = any(&v62);
								if v63 {
									v65 = ifa9727419ce86bc3(cx, fp.wrapping_add(14848), v62[0], v62[1], a0, a1, v32);
									v67 = bsl_r(v62, ceq_r(v65, R([vdupq_n_u32(0); 2])), v60);
									v70 = v67;
									break 'b20;
								} else {
									v70 = v60;
									break 'b20;
								}
							}
							'b23: {
								v71 = v70;
								v72 = bic_r(v22, v71);
								v73 = any(&v72);
								if v73 {
									v75 = i3b137c61f327234b(cx, fp.wrapping_add(14848), v72[0], v72[1], a0, a1, v32);
									v76 = bsl_r(v72, v75, v70);
									v79 = v76;
									break 'b23;
								} else {
									v79 = v70;
									break 'b23;
								}
							}
							'b26: {
								v80 = v79;
								v81 = bic_r(v22, v80);
								v82 = any(&v81);
								if v82 {
									v84 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v32 as u32); i1d78a208807c460d(cx, fp.wrapping_add(14848), v81[0], v81[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v248, v249) };
									v86 = bsl_r(v81, ceq_r(v84, splat(4294967295u32 as u32)), v79);
									v89 = v86;
									break 'b26;
								} else {
									v89 = v79;
									break 'b26;
								}
							}
							'b31: {
								v90 = v89;
								v91 = and_r(v22, v90);
								v92 = bic_r(v22, v91);
								v93 = bic_r(v92, v21);
								v94 = any(&v93);
								if v94 {
									v96 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v32 as u32); i6853f61c28573b91(cx, fp.wrapping_add(14848), v93[0], v93[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v27[0], v27[1], v27[2], v27[3], v40[0], v40[1], v40[2], v40[3]) };
									v97 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)) as *const u32).add(4 * r))));
									v99 = ceq_r(v97, splat(0u32 as u32));
									v100 = and_r(v93, v99);
									v101 = orr_r(v91, v100);
									v102 = bic_r(v93, v101);
									v103 = bic_r(v102, v21);
									v104 = any(&v103);
									if v104 {
										(v113, v114, v115) = (v103, 0u32, splat(0u32 as u32));
										'l32: loop {
											'b41: {
												v116 = any(&v113);
												if v116 {
													v128 = clt_r(splat(v114 as u32), v18);
													v129 = and_r(v113, v128);
													v130 = any(&v129);
													if v130 {
														'b48: {
															v133 = fla((fp as u64).wrapping_add(12544), 8);
															stj_u64(v129, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(12544)).wrapping_add(j as u64 * 8)) as *mut u8);
															v135 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(a2 as u32); i7c4af4e21dc0a3a4(cx, fp.wrapping_add(14848), v129[0], v129[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v114, v133[0], v133[1], v133[2], v133[3]) };
															v136 = ceq_r(v135, splat(1u32 as u32));
															v137 = v136;
															v138 = and_r(v129, v137);
															v139 = any(&v138);
															if v139 {
																v142 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v143 = { let c0: R<4> = splat64(a0 as u64); i7c2db48954c2f4e8(cx, fp.wrapping_add(14848), v138[0], v138[1], c0[0], c0[1], c0[2], c0[3], a1, v142[0], v142[1], v142[2], v142[3], a3[0], a3[1], a3[2], a3[3]) };
																v145 = bsl_r(v138, ceq_r(v143, R([vdupq_n_u32(0); 2])), v136);
																v148 = v145;
																break 'b48;
															} else {
																v148 = v136;
																break 'b48;
															}
														}
														'b55: {
															v149 = v148;
															v150 = and_r(v129, v149);
															v151 = any(&v150);
															if v151 {
																v153 = ld64n((fp as u64).wrapping_add(12544) as u64);
																v154 = ic52f984e8e7876d6(cx, fp.wrapping_add(14848), v150[0], v150[1], a0, a1, v32, v153[0], v153[1], v153[2], v153[3]);
																v156 = bsl_r(v150, ceq_r(v154, R([vdupq_n_u32(0); 2])), v148);
																v159 = v156;
																break 'b55;
															} else {
																v159 = v148;
																break 'b55;
															}
														}
														v160 = v159;
														v161 = and_r(v129, v160);
														v162 = bsl_r(v161, splat(1u32 as u32), v115);
														v163 = bic_r(v129, v21);
														v164 = any(&v163);
														if v164 {
															v166 = v114.wrapping_add(1u32);
															(v113, v114, v115) = (v163, v166, v162);
															continue 'l32;
														} else {
															v118 = v162;
															break 'b41;
														}
													} else {
														v118 = v115;
														break 'b41;
													}
												} else {
													v118 = v115;
													break 'b41;
												}
											}
											v120 = cne_r(v118, splat(0u32 as u32));
											v121 = and_r(v103, v120);
											v122 = orr_r(v101, v121);
											v123 = bic_r(v103, v122);
											v124 = bic_r(v123, v21);
											v125 = any(&v124);
											if v125 {
												v169 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
												v171 = cne_r(v169, splat(4294967295u32 as u32));
												v172 = and_r(v124, v171);
												v173 = bic_r(v124, v171);
												v174 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r))));
												v175 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r))));
												v176 = bsl_r(v173, v175, v174);
												v178 = ceq_r(v176, splat(4294967295u32 as u32));
												v179 = and_r(v124, v178);
												v180 = orr_r(v122, v179);
												v181 = bic_r(v124, v180);
												v182 = bic_r(v181, v21);
												v183 = any(&v182);
												if v183 {
													v186 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v32 as u32); i6853f61c28573b91(cx, fp.wrapping_add(14848), v182[0], v182[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], a3[0], a3[1], a3[2], a3[3], v40[0], v40[1], v40[2], v40[3]) };
													v188 = ceq_r(v186, splat(0u32 as u32));
													v189 = and_r(v182, v188);
													v190 = orr_r(v180, v189);
													v191 = bic_r(v182, v190);
													v192 = bic_r(v191, v21);
													v193 = any(&v192);
													if v193 {
														v196 = fla((fp as u64).wrapping_add(12800), 4);
														v250 = (fp as u64).wrapping_add(12800);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v192, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v198 = fla((fp as u64).wrapping_add(13056), 4);
														v251 = (fp as u64).wrapping_add(13056);
														{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v192, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(13056)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
														v200 = fla((fp as u64).wrapping_add(13312), 8);
														stj_u64(v192, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(13312)).wrapping_add(j as u64 * 8)) as *mut u8);
														v202 = i467e05364fbc6ba1(cx, fp.wrapping_add(14848), v192[0], v192[1], a0, a1, v32);
														v203 = i74d5eefe9c10f04a(cx, fp.wrapping_add(14848), v192[0], v192[1], v202[0], v202[1], v186[0], v186[1], v250);
														v204 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r))));
														v205 = { let c0: R<4> = splat64(a0 as u64); i8ef737cea2c2d422(cx, fp.wrapping_add(14848), v192[0], v192[1], c0[0], c0[1], c0[2], c0[3], v176[0], v176[1], v203[0], v203[1], v203[2], v203[3], v204[0], v204[1], v200[0], v200[1], v200[2], v200[3]) };
														v206 = if18c8cbf0f4e011e(cx, fp.wrapping_add(14848), v192[0], v192[1], a0, v176[0], v176[1], 0u64, 0u32);
														v207 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); let c2: R<2> = splat(v32 as u32); i7e5d2b6c15928b1c(cx, fp.wrapping_add(14848), v192[0], v192[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], v176[0], v176[1], v186[0], v186[1], v206[0], v206[1], v206[2], v206[3], v251) };
														v209 = lt64(v207, v33);
														v210 = and_r(v192, v209);
														v211 = bsl_w(v210, v207, v33);
														v212 = add64(v34, v205);
														v214 = lt64(v212, v34);
														v215 = bic_r(v192, v214);
														v217 = bsl_w(v192, bsl_w(v215, v212, splat64(18446744073709551615u64 as u64)), v34);
														v218 = bsl_r(v192, splat(1u32 as u32), v35);
														(v107, v108, v109) = (v211, v217, v218);
														break 'b31;
													} else {
														(v107, v108, v109) = (v33, v34, v35);
														break 'b31;
													}
												} else {
													(v107, v108, v109) = (v33, v34, v35);
													break 'b31;
												}
											} else {
												(v107, v108, v109) = (v33, v34, v35);
												break 'b31;
											}
										}
									} else {
										(v107, v108, v109) = (v33, v34, v35);
										break 'b31;
									}
								} else {
									(v107, v108, v109) = (v33, v34, v35);
									break 'b31;
								}
							}
							if v23 {
								v221 = v32.wrapping_add(1u32);
								if v23 {
									if ((v221 < v17)) {
										(v32, v33, v34, v35) = (v221, v107, v108, v109);
										continue 'l9;
									} else {
										(v44, v45, v46) = (v109, v107, v108);
										break 'b8;
									}
								} else {
									(v44, v45, v46) = (v109, v107, v108);
									break 'b8;
								}
							} else {
								(v44, v45, v46) = (v109, v107, v108);
								break 'b8;
							}
						}
					} else {
						(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v44, v45, v46) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v230 = cne_r(v44, splat(0u32 as u32));
					v231 = and_r(v22, v230);
					v232 = bic_r(v22, v230);
					v233 = any(&v231);
					if v233 {
						v236 = i07c44e30126233ed(cx, fp.wrapping_add(14848), v231[0], v231[1], v46[0], v46[1], v46[2], v46[3], 65536u64);
						v237 = add64(v45, v236);
						v239 = lt64(v237, v45);
						v240 = bic_r(v231, v239);
						v241 = bsl_w(v240, v237, splat64(18446744073709551615u64 as u64));
						v244 = v241;
						break 'b17;
					} else {
						v244 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v246 = bsl_w(v22, bsl_w(v232, splat64(18446744073709551615u64 as u64), v244), splat64(18446744073709551615u64 as u64));
				v30 = v246;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe extern "C" fn i01f4cbfada16e6bd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `runs_get`, called.
pub(super) unsafe extern "C" fn i02046eb0ff24ad87(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `wave_head_count_items_inner`, called.
pub(super) unsafe extern "C" fn i022999e7f06cd2c3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v109[0], v109[1], v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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

/// `i128_line`, called.
pub(super) unsafe extern "C" fn i023799b07724ac9e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v5: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	v5 = k;
	v11 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v12 = a1;
	v13 = mul64(v11, v12);
	v14 = { let w0 = l64(v11); let w1 = l64(v12); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v16 = lt64s(a1, splat64((0i64 as i64) as u64));
	v17 = bic_r(v5, v16);
	v19 = sub64(v14, bsl_w(v17, splat64(0u64 as u64), v11));
	v20 = shr64(v13, (16u64 as u32) % 64);
	v22 = orr_r(v20, shl64(v19, (48u64 as u32) % 64));
	v24 = sar64(v19, ((16i64 as i64) as u32) % 64);
	v25 = fla((fp as u64).wrapping_add(1536), 16);
	v26 = add64(splat64(a2 as u64), v25);
	stj_u64(v5, v22, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v5, v24, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	return ;
}

/// `text_next`, called.
pub(super) unsafe extern "C" fn i02dc0db836a68010(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v173: u32;
	let mut v176: u32;
	let mut v177: R<2>;
	let mut v64: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v171: R<2>;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = i3491e5962a2801ae(cx, fp.wrapping_add(2560), v5[0], v5[1], 92u32, a2);
							v41 = splat(v101 as u32);
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = i3491e5962a2801ae(cx, fp.wrapping_add(2560), v5[0], v5[1], 34u32, a2);
															(v111, v112) = (v11, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v21);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v21);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v21);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v21);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v21);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, splat(v21 as u32));
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = i3491e5962a2801ae(cx, fp.wrapping_add(2560), v111[0], v111[1], 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v11, v144);
													break 'b28;
												} else {
													v41 = splat(v112 as u32);
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = i3491e5962a2801ae(cx, fp.wrapping_add(2560), v115[0], v115[1], 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v11, v148);
												break 'b30;
											} else {
												v41 = splat(v116 as u32);
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = i3491e5962a2801ae(cx, fp.wrapping_add(2560), v119[0], v119[1], 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v11, v152);
											break 'b29;
										} else {
											v41 = splat(v120 as u32);
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = i3491e5962a2801ae(cx, fp.wrapping_add(2560), v123[0], v123[1], 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v11, v156);
										break 'b31;
									} else {
										v41 = splat(v124 as u32);
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = id202cdb59748eb82(cx, fp.wrapping_add(2560), v127[0], v127[1], a0, a1);
										v161 = ceq_r(v159, splat(4294967295u32 as u32));
										v162 = bic_r(v127, v161);
										v163 = any(&v162);
										if v163 {
											v166 = ic807c286a9aba43a(cx, fp.wrapping_add(2560), v162[0], v162[1], v159[0], v159[1], a2);
											v167 = bsl_r(v162, v166, splat(4294967295u32 as u32));
											v170 = v167;
											break 'b51;
										} else {
											v170 = splat(4294967295u32 as u32);
											break 'b51;
										}
									}
									v171 = bsl_r(v127, v170, splat(v128 as u32));
									(v131, v132) = (v11, v171);
									break 'b32;
								} else {
									v41 = splat(v128 as u32);
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v173 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v173.wrapping_sub(1u32));
								v176 = i3491e5962a2801ae(cx, fp.wrapping_add(2560), v131[0], v131[1], 92u32, a2);
								v177 = bsl_r(v131, splat(v176 as u32), v132);
								v41 = v177;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = splat(v55 as u32);
								break 'b3;
							}
						} else {
							v41 = splat(v55 as u32);
							break 'b3;
						}
					} else {
						v41 = splat(v55 as u32);
						break 'b3;
					}
				}
			} else {
				v41 = splat(v55 as u32);
				break 'b3;
			}
		}
	}
	return v41;
}

/// `replaced_one`, called.
pub(super) unsafe extern "C" fn i02ee19e9d4b3e66c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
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
	let mut v142: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v182: u64;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v76: R<2>;
	let mut v150: R<2>;
	let mut v193: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v152: u32;
	let mut v157: u64;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v96: R<2>;
	let mut v153: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v102: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v171: u32;
	let mut v215: R<2>;
	let mut v104: R<2>;
	let mut v139: R<2>;
	let mut v221: R<4>;
	let mut v222: u64;
	let mut v226: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v235: bool;
	let mut v309: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v303: R<4>;
	let mut v304: u64;
	let mut v307: u32;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v229: R<2>;
	let mut v131: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v252: R<2>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v258: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v378: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v260: R<2>;
	let mut v295: R<2>;
	let mut v380: u32;
	let mut v385: R<2>;
	let mut v387: u64;
	let mut v388: R<2>;
	let mut v326: R<2>;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: u64;
	let mut v274: R<2>;
	let mut v381: R<2>;
	let mut v382: R<4>;
	let mut v330: R<2>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v401: u32;
	let mut v332: R<2>;
	let mut v367: u32;
	let mut v287: u32;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: u64;
	let mut v346: R<2>;
	let mut v336: R<2>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v359: u32;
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
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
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
									v61 = fla((fp as u64).wrapping_add(7680), 368);
									v62 = fla((fp as u64).wrapping_add(19456), 368);
									v63 = (fp as u64).wrapping_add(19456);
									v64 = (fp as u64).wrapping_add(62976);
									if1d365d366996b76(cx, fp.wrapping_add(44032), v40[0], v40[1], a0, a1, a2, a3[0], a3[1], a5, v63.wrapping_sub(v64));
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19456), &v40, 368);
									v68 = i691e8341fed40b62(cx, fp.wrapping_add(44032), v40[0], v40[1], v61[0], v61[1], v61[2], v61[3]);
									(v71, v72, v73) = (v40, v68, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v74 = any(&v71);
											if v74 {
												v82 = cne_r(v72, splat(4294967295u32 as u32));
												v83 = and_r(v71, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i6ee34578927db737(cx, fp.wrapping_add(44032), v83[0], v83[1], a0, a1, v72[0], v72[1], a2, a3[0], a3[1], a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v106, v107) = (v89, 0u32);
																				'l69: loop {
																					v108 = add_r(splat(a7 as u32), v73);
																					v109 = { let c0: R<2> = splat(a1 as u32); let c1: R<2> = splat(v107 as u32); i25466ebc2c50bb89(cx, fp.wrapping_add(44032), v106[0], v106[1], a0, c0[0], c0[1], v72[0], v72[1], c1[0], c1[1]) };
																					{ let c0: R<2> = splat(v107 as u32); i9561afe9d339cb2e(cx, fp.wrapping_add(44032), v106[0], v106[1], a6, v108[0], v108[1], c0[0], c0[1], v109[0], v109[1], v109[2], v109[3]) };
																					v111 = bic_r(v106, v29);
																					v112 = any(&v111);
																					if v112 {
																						v131 = v107.wrapping_add(1u32);
																						if v112 {
																							if ((v131 < a4)) {
																								(v106, v107) = (v111, v131);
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
																	v114 = bic_r(v89, v29);
																	v115 = add_r(splat(a7 as u32), v73);
																	v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v118 = mul_r(splat(4u32 as u32), v115);
																	{ let i = words2(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let c0: R<2> = splat((-1i64 as i32) as u32); ie89bf9ae9270f598(cx, fp.wrapping_add(45568), v114[0], v114[1], a6, v115[0], v115[1], c0[0], c0[1]) };
																	v102 = v114;
																	break 'b54;
																} else {
																	v102 = v89;
																	break 'b54;
																}
															}
															v104 = bsl_r(v102, add_r(v73, splat(1u32 as u32)), v73);
															v96 = v104;
															break 'b45;
														} else {
															v96 = v73;
															break 'b45;
														}
													}
													v97 = bic_r(v83, v29);
													v98 = any(&v97);
													if v98 {
														v139 = i691e8341fed40b62(cx, fp.wrapping_add(44032), v97[0], v97[1], v61[0], v61[1], v61[2], v61[3]);
														(v71, v72, v73) = (v97, v139, v96);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v73;
													break 'b31;
												}
											} else {
												v76 = v73;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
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
				v142 = (a1 == 4294967295u32);
				if v142 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v152 = 0u32;
										'l39: loop {
											v153 = ie1691c7da75cbff1(cx, fp.wrapping_add(44032), v51[0], v51[1], a2, a3[0], a3[1], v152);
											ia07f5a77230c2271(cx, fp.wrapping_add(44032), v51[0], v51[1], a6, a7, v152, v153[0], v153[1], v153[2], v153[3]);
											if v52 {
												v171 = v152.wrapping_add(1u32);
												if v52 {
													if ((v171 < a4)) {
														v152 = v171;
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
							v157 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v157.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							iceda232fe1c48df0(cx, fp.wrapping_add(45568), v51[0], v51[1], a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v150 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v150;
					break 'b5;
				} else {
					if v52 {
						v179 = fla((fp as u64).wrapping_add(7424), 368);
						v180 = fla((fp as u64).wrapping_add(19200), 368);
						v181 = (fp as u64).wrapping_add(19200);
						v182 = (fp as u64).wrapping_add(62976);
						if1d365d366996b76(cx, fp.wrapping_add(44032), v51[0], v51[1], a0, a1, a2, a3[0], a3[1], a5, v181.wrapping_sub(v182));
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19200), &v51, 368);
						v186 = i691e8341fed40b62(cx, fp.wrapping_add(44032), v51[0], v51[1], v179[0], v179[1], v179[2], v179[3]);
						(v189, v190, v191, v192) = (v51, v186, v50, v49);
						'l28: loop {
							'b42: {
								v193 = any(&v189);
								if v193 {
									v201 = cne_r(v190, splat(4294967295u32 as u32));
									v202 = and_r(v189, v201);
									v203 = any(&v202);
									if v203 {
										v206 = i6ee34578927db737(cx, fp.wrapping_add(44032), v202[0], v202[1], a0, a1, v190[0], v190[1], a2, a3[0], a3[1], a4);
										v207 = v206;
										v208 = and_r(v202, v207);
										v209 = bsl_r(v208, splat(0u32 as u32), v191);
										v210 = orr_r(v192, v208);
										v211 = bic_r(v202, v210);
										v212 = any(&v211);
										if v212 {
											v215 = i691e8341fed40b62(cx, fp.wrapping_add(44032), v211[0], v211[1], v179[0], v179[1], v179[2], v179[3]);
											(v189, v190, v191, v192) = (v211, v215, v209, v210);
											continue 'l28;
										} else {
											(v195, v196) = (v210, v209);
											break 'b42;
										}
									} else {
										(v195, v196) = (v192, v191);
										break 'b42;
									}
								} else {
									(v195, v196) = (v192, v191);
									break 'b42;
								}
							}
							v197 = bic_r(v51, v195);
							v198 = any(&v197);
							if v198 {
								'b77: {
									if ((a5 > 0u32)) {
										v221 = fla((fp as u64).wrapping_add(31232), 368);
										v222 = (fp as u64).wrapping_add(31232);
										if1d365d366996b76(cx, fp.wrapping_add(44032), v197[0], v197[1], a0, a1, a2, a3[0], a3[1], a5, v222.wrapping_sub(v182));
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31232), &v197, 368);
										v226 = i691e8341fed40b62(cx, fp.wrapping_add(44032), v197[0], v197[1], v179[0], v179[1], v179[2], v179[3]);
										(v232, v233, v234) = (v197, v226, splat(0u32 as u32));
										'l66: loop {
											v235 = any(&v232);
											if v235 {
												v238 = cne_r(v233, splat(4294967295u32 as u32));
												v239 = and_r(v232, v238);
												v240 = any(&v239);
												if v240 {
													'b92: {
														v243 = i6ee34578927db737(cx, fp.wrapping_add(44032), v239[0], v239[1], a0, a1, v233[0], v233[1], a2, a3[0], a3[1], a5);
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = any(&v245);
														if v246 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v246 {
																			if ((0u32 < a4)) {
																				(v262, v263) = (v245, 0u32);
																				'l114: loop {
																					v264 = add_r(splat(a7 as u32), v234);
																					v265 = ia3bb94f268af5fdf(cx, fp.wrapping_add(44032), v262[0], v262[1], a0, a1, v233[0], v233[1], v263);
																					i66de3f004b0ce84b(cx, fp.wrapping_add(44032), v262[0], v262[1], a6, v264[0], v264[1], v263, v265[0], v265[1], v265[2], v265[3]);
																					v267 = bic_r(v262, v195);
																					v268 = any(&v267);
																					if v268 {
																						v287 = v263.wrapping_add(1u32);
																						if v268 {
																							if ((v287 < a4)) {
																								(v262, v263) = (v267, v287);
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
																	v270 = bic_r(v245, v195);
																	v271 = add_r(splat(a7 as u32), v234);
																	v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v274 = mul_r(splat(4u32 as u32), v271);
																	{ let i = words2(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let c0: R<2> = splat((-1i64 as i32) as u32); ie89bf9ae9270f598(cx, fp.wrapping_add(45568), v270[0], v270[1], a6, v271[0], v271[1], c0[0], c0[1]) };
																	v258 = v270;
																	break 'b99;
																} else {
																	v258 = v245;
																	break 'b99;
																}
															}
															v260 = bsl_r(v258, add_r(v234, splat(1u32 as u32)), v234);
															v252 = v260;
															break 'b92;
														} else {
															v252 = v234;
															break 'b92;
														}
													}
													v253 = bic_r(v239, v195);
													v254 = any(&v253);
													if v254 {
														v295 = i691e8341fed40b62(cx, fp.wrapping_add(44032), v253[0], v253[1], v179[0], v179[1], v179[2], v179[3]);
														(v232, v233, v234) = (v253, v295, v252);
														continue 'l66;
													} else {
														v229 = v252;
														break 'b77;
													}
												} else {
													v229 = v234;
													break 'b77;
												}
											} else {
												v229 = v234;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v142 {
												v309 = 0u32;
												break 'b72;
											} else {
												v299 = (fp as u64).wrapping_add(49920);
												v300 = (fp as u64).wrapping_add(61952);
												i494f3c76fea64db8(cx, fp.wrapping_add(53248), v197[0], v197[1], a0, a1, v299.wrapping_sub(v300));
												v303 = fla((fp as u64).wrapping_add(49920), 80);
												v304 = (l64(v303)[first(&v197) & 7] as u64);
												core::ptr::copy((v304 as u64) as *const u8, (v299 as u64) as *mut u8, 80);
												v307 = (((v299.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v309 = v307;
												break 'b72;
											}
										}
										if v198 {
											if ((0u32 < v309)) {
												(v311, v312) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v313 = i3ba914225e9d2131(cx, fp.wrapping_add(44032), v197[0], v197[1], a0, a1, v311);
														v314 = v313;
														v315 = and_r(v197, v314);
														v316 = any(&v315);
														if v316 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v316 {
																			if ((0u32 < a4)) {
																				(v334, v335) = (v315, 0u32);
																				'l135: loop {
																					v336 = add_r(splat(a7 as u32), v312);
																					v337 = i031dc5d566106251(cx, fp.wrapping_add(44032), v334[0], v334[1], a0, a1, v311, v335);
																					i66de3f004b0ce84b(cx, fp.wrapping_add(44032), v334[0], v334[1], a6, v336[0], v336[1], v335, v337[0], v337[1], v337[2], v337[3]);
																					v339 = bic_r(v334, v195);
																					v340 = any(&v339);
																					if v340 {
																						v359 = v335.wrapping_add(1u32);
																						if v340 {
																							if ((v359 < a4)) {
																								(v334, v335) = (v339, v359);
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
																	v342 = bic_r(v315, v195);
																	v343 = add_r(splat(a7 as u32), v312);
																	v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v346 = mul_r(splat(4u32 as u32), v343);
																	{ let i = words2(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	{ let c0: R<2> = splat((-1i64 as i32) as u32); ie89bf9ae9270f598(cx, fp.wrapping_add(45568), v342[0], v342[1], a6, v343[0], v343[1], c0[0], c0[1]) };
																	v330 = v342;
																	break 'b119;
																} else {
																	v330 = v315;
																	break 'b119;
																}
															}
															v332 = bsl_r(v330, add_r(v312, splat(1u32 as u32)), v312);
															v326 = v332;
															break 'b113;
														} else {
															v326 = v312;
															break 'b113;
														}
													}
													if v198 {
														v367 = v311.wrapping_add(1u32);
														if v198 {
															if ((v367 < v309)) {
																(v311, v312) = (v367, v326);
																continue 'l96;
															} else {
																v229 = v326;
																break 'b77;
															}
														} else {
															v229 = v326;
															break 'b77;
														}
													} else {
														v229 = v326;
														break 'b77;
													}
												}
											} else {
												v229 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v229 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v198 {
												if ((0u32 < a4)) {
													v380 = 0u32;
													'l110: loop {
														v381 = add_r(splat(a7 as u32), v229);
														v382 = ie1691c7da75cbff1(cx, fp.wrapping_add(44032), v197[0], v197[1], a2, a3[0], a3[1], v380);
														i66de3f004b0ce84b(cx, fp.wrapping_add(44032), v197[0], v197[1], a6, v381[0], v381[1], v380, v382[0], v382[1], v382[2], v382[3]);
														if v198 {
															v401 = v380.wrapping_add(1u32);
															if v198 {
																if ((v401 < a4)) {
																	v380 = v401;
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
										v385 = add_r(splat(a7 as u32), v229);
										v387 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v388 = mul_r(splat(4u32 as u32), v385);
										stg_u32_o((0u64.wrapping_add((v387 as u64)).wrapping_add((a6 as u64))) as *mut u8, v388, 1, v197, splat((1i64 as i32) as u32));
										{ let c0: R<2> = splat((1i64 as i32) as u32); ie89bf9ae9270f598(cx, fp.wrapping_add(45568), v197[0], v197[1], a6, v385[0], v385[1], c0[0], c0[1]) };
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v378 = bsl_r(v197, add_r(v229, splat(1u32 as u32)), v196);
								v44 = v378;
								break 'b5;
							} else {
								v44 = v196;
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

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i031dc5d566106251(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u64;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v13: R<4>;
	v0 = k;
	v5 = ia112bd4f39d41075(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	v7 = (fp as u64).wrapping_add(18432);
	i494f3c76fea64db8(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, v5, v6.wrapping_sub(v7));
	v10 = fla((fp as u64).wrapping_add(6400), 80);
	v11 = (l64(v10)[first(&v0) & 7] as u64);
	core::ptr::copy((v11 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v13 = ib1619a471b5c513c(cx, fp.wrapping_add(9728), v0[0], v0[1], v6, a2, a3);
	return v13;
}

