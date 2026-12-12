//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `cache_open_open_inner`, called.
pub(super) unsafe extern "C" fn i167c652ca150d279(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v62: R<4>;
	let mut v63: u64;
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
	let mut v99: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: bool;
	let mut v129: u64;
	let mut v130: bool;
	let mut v133: bool;
	let mut v136: u64;
	let mut v140: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(38400);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(21504), v15[0], v15[1], v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v15) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = i21caf6f2fed31640(cx, fp.wrapping_add(21504), v15[0], v15[1], a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i7ae4700ab417ae6a(cx, fp.wrapping_add(21504), v15[0], v15[1], v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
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
			v99 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v104 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v99, splat(v104 as u32));
			v107 = and_r(v15, v106);
			v108 = bic_r(v15, v107);
			v109 = any(&v108);
			if v109 {
				v112 = cne_r(v99, splat(0u32 as u32));
				v113 = and_r(v108, v112);
				v114 = orr_r(v107, v113);
				v115 = bic_r(v108, v114);
				v116 = any(&v115);
				if v116 {
					'b14: {
						v120 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v121 = ifb64803d849ff25c(cx, fp.wrapping_add(21504), v115[0], v115[1], v58, v120);
						v122 = (((v76 as u64)) as *const u64).read_unaligned();
						v123 = v121.wrapping_add(336u64);
						v124 = (((v123 as u64)) as *const u64).read_unaligned();
						v125 = (v124 == 0u64);
						if v125 {
							v129 = (((v121.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v130 = (v129 == v122);
							v133 = v130;
							break 'b14;
						} else {
							v133 = v125;
							break 'b14;
						}
					}
					'b17: {
						(((v121.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v136 = v121.wrapping_add(344u64);
						if v133 {
							v140 = 1u32;
							break 'b17;
						} else {
							v140 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v136 as u64)) as *mut u64).write_unaligned(((v140 as u64)));
						if ((!v133)) {
							(((v121.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v123 as u64)) as *mut u64).write_unaligned(1u64);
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

/// `ukl_tg_min`, called.
pub(super) unsafe extern "C" fn i1680ec648c3850be(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v38: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v39: u32;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(7));
		v11 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
		v12 = a2.checked_div(8u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v11, 4, v20, splat(v17 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v51 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v44, v34), 4);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = ld_u32(base_on(&v54, 0u64.wrapping_add((a3 as u64))), ix_on(v54, v34), 4);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(8u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words2(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `wv_wave`, called.
pub(super) unsafe extern "C" fn i16adaf3d435adaf1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	v1 = k;
	v7 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `plan_lines_fold_inner`, called.
pub(super) unsafe extern "C" fn i16be31374ef56e7a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(44544);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(27648), v8[0], v8[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(27648), v8[0], v8[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27648), v8[0], v8[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				if ((v107 != 0u64)) {
					v112 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v113 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v103[0], v103[1], v53, v112);
					{ let c0: R<2> = add_r(splat(336u32 as u32), mul_r(splat(4488u32 as u32), v94)); i7c98dd23163e9bfc(cx, fp.wrapping_add(27648), v103[0], v103[1], v113, c0[0], c0[1]) };
					return ;
				} else {
					if v104 {
						v119 = (fp as u64).wrapping_add(19968);
						v120 = (fp as u64).wrapping_add(43008);
						i98d02dd87965e9a9(cx, fp.wrapping_add(27648), v103[0], v103[1], v53, v71, v119.wrapping_sub(v120));
						v123 = fla((fp as u64).wrapping_add(19968), 216);
						v124 = (l64(v123)[first(&v103) & 7] as u64);
						core::ptr::copy((v124 as u64) as *const u8, (v119 as u64) as *mut u8, 216);
						v127 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v128 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v103[0], v103[1], v53, v127);
						v130 = (((v68.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v131 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v103[0], v103[1], v53, v130);
						v133 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v134 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v103[0], v103[1], v53, v133);
						i915ccce2e2b3915a(cx, fp.wrapping_add(27648), v103[0], v103[1], v119, v128, v131, v134, v94[0], v94[1]);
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

/// `order_open_items`'s chunk of every lane.
pub(super) unsafe fn i16c38c78c2ee67dc(cx: Cx) {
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
	i38ff27d2521f42ef(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `named_row`, called.
pub(super) unsafe extern "C" fn i17015d0f81f97e12(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v87: R<4>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: R<4>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v92: u64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v94: u64;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v95: u64;
	let mut v51: R<4>;
	let mut v96: u64;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: u32;
	let mut v69: R<2>;
	let mut v71: u64;
	let mut v98: u64;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v79: u32;
	v0 = k;
	v87 = fla((fp as u64).wrapping_add(0), 4);
	v88 = (fp as u64).wrapping_add(0);
	v89 = a3.wrapping_sub(v88);
	v90 = add64(v87, splat64(v89 as u64));
	v14 = fla((fp as u64).wrapping_add(7424), 4);
	zrow((fp as u64).wrapping_add(7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let v = v17; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v19 = fla((fp as u64).wrapping_add(7552), 4);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let v = v21; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	v23 = fla((fp as u64).wrapping_add(7680), 4);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let v = v25; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					v33 = fla((fp as u64).wrapping_add(8448), 4);
					v35 = ((v32 as u64)).wrapping_mul(8u64);
					v92 = v35.wrapping_shl(5u64 as u32);
					v36 = add64(v33, splat64(v92 as u64));
					v37 = lda_u64(a1, v0);
					v38 = lo::<2, 4>(v37);
					v40 = ((v28 as u64)).wrapping_mul(4u64);
					v94 = v40.wrapping_shl(5u64 as u32);
					v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424).wrapping_add((v94 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v44 = { let c0: R<2> = add_r(v42, splat(v32 as u32)); i11d3dffd7bfad631(cx, fp.wrapping_add(10752), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], v38[0], v38[1], a2[0], a2[1], c0[0], c0[1]) };
					{ let v: R<4> = v44; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v92 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v92 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v92 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v92 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					if v30 {
						v59 = v32.wrapping_add(1u32);
						if v30 {
							if ((v59 < 4u32)) {
								v32 = v59;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v48 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v49 = lo::<2, 4>(v48);
			v50 = fla((fp as u64).wrapping_add(8448), 4);
			v95 = (fp as u64).wrapping_add(8448);
			v51 = fla((fp as u64).wrapping_add(9472), 4);
			v96 = (fp as u64).wrapping_add(9472);
			v52 = ie1447eafebe94c1f(cx, fp.wrapping_add(10752), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], v49[0], v49[1], v95, v96);
			v53 = v52;
			v54 = and_r(v0, v53);
			v55 = any(&v54);
			if v55 {
				v69 = bsl_r(v54, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v71 = ((v28 as u64)).wrapping_mul(4u64);
				v98 = v71.wrapping_shl(5u64 as u32);
				v72 = add64(v90, splat64(v98 as u64));
				v73 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = v73; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v89 as u64)).wrapping_add((v98 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v54, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v89 as u64)).wrapping_add((v98 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v77 = v69;
				break 'b12;
			} else {
				v77 = v29;
				break 'b12;
			}
		}
		if v30 {
			v79 = v28.wrapping_add(1u32);
			if v30 {
				if ((v79 < 3u32)) {
					(v28, v29) = (v79, v77);
					continue 'l1;
				} else {
					return v77;
				}
			} else {
				return v77;
			}
		} else {
			return v77;
		}
	}
}

/// `wv_xfits_but`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i17070769053446ad(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v34: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v112: u32;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	v2 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v20 = false;
	v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v26, v27, v28, v29) = (v2, 0u32, splat(if v20 { u32::MAX } else { 0 }), v11);
	'l1: loop {
		'b6: {
			v30 = any(&v26);
			if v30 {
				v37 = add_r(a2, splat(8u32 as u32));
				v40 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v26, v37), 1);
				v42 = clt_r(splat(v27 as u32), v40);
				v43 = and_r(v26, v42);
				v44 = any(&v43);
				if v44 {
					'b9: {
						v49 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27)));
						v50 = add_r(a2, splat(v49 as u32));
						v53 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v43, v50), 1);
						v55 = ceq_r(v53, splat(3u32 as u32));
						v56 = and_r(v43, v55);
						v57 = bic_r(v43, v55);
						v58 = any(&v56);
						if v58 {
							v61 = i61dc86e3e28ed613(cx, fp.wrapping_add(12288), v56[0], v56[1], a0, v24, a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], v27);
							v62 = add_r(v50, splat(4u32 as u32));
							v65 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v56, v62), 1);
							v68 = { let c0: R<2> = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v65.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)); i9176daa2b2179cbc(cx, fp.wrapping_add(12288), v56[0], v56[1], a0, v24, a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], c0[0], c0[1]) };
							v70 = ne64(v61, v68);
							v71 = and_r(v56, v70);
							v72 = bsl_r(v71, splat(if false { u32::MAX } else { 0 }), v28);
							v73 = orr_r(v29, v71);
							(v76, v77) = (v72, v73);
							break 'b9;
						} else {
							(v76, v77) = (v28, v29);
							break 'b9;
						}
					}
					'b14: {
						v78 = any(&v57);
						if v78 {
							'b15: {
								v80 = cne_r(splat(v27 as u32), a6);
								v81 = v80;
								v82 = and_r(v57, v81);
								v83 = any(&v82);
								if v83 {
									v91 = i1af99dd4a8f2db0b(cx, fp.wrapping_add(12288), v82[0], v82[1], a0, a1[0], a1[1], a2[0], a2[1], v27);
									v92 = bsl_r(v82, v91, v80);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v80;
									break 'b15;
								}
							}
							'b20: {
								v96 = v95;
								v97 = and_r(v57, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i61dc86e3e28ed613(cx, fp.wrapping_add(12288), v97[0], v97[1], a0, v24, a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], v27);
									v101 = ib4a447af42516879(cx, fp.wrapping_add(12288), v97[0], v97[1], a0, a1[0], a1[1], a2[0], a2[1], v27);
									v103 = bsl_r(v97, ne64(v100, v101), v95);
									v106 = v103;
									break 'b20;
								} else {
									v106 = v95;
									break 'b20;
								}
							}
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v76);
							v110 = orr_r(v77, v108);
							(v86, v87) = (v110, v109);
							break 'b14;
						} else {
							(v86, v87) = (v77, v76);
							break 'b14;
						}
					}
					v88 = bic_r(v43, v86);
					v89 = any(&v88);
					if v89 {
						v112 = v27.wrapping_add(1u32);
						(v26, v27, v28, v29) = (v88, v112, v87, v86);
						continue 'l1;
					} else {
						(v32, v33) = (v86, v87);
						break 'b6;
					}
				} else {
					(v32, v33) = (v29, v28);
					break 'b6;
				}
			} else {
				(v32, v33) = (v29, v28);
				break 'b6;
			}
		}
		v34 = bic_r(v2, v32);
		return bsl_r(v34, splat(if true { u32::MAX } else { 0 }), v33);
	}
}

/// `replace_rows_header_items`'s chunk of every lane.
pub(super) unsafe fn i17204b45dfcf3e39(cx: Cx) {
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
	ib1e1e4b4ee510ddc(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe extern "C" fn i17325c1e72b3dfec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v34: u32;
	'b3: {
		v1 = k;
		v11 = i756ab22554008e31(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2, a3);
		v13 = (v11.wrapping_shr(32u64 as u32) as u32);
		v14 = (v11 as u32);
		if ((v14 == 4294967295u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v18 = ia8e0026196548ce1(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, v13, 0u32, 4u32);
			v19 = (v18 as u32);
			if ((1u32 <= v14)) {
				(v24, v25) = (1u32, v19);
				'l6: loop {
					v28 = i73fbbfa509459c92(cx, fp.wrapping_add(3072), v1[0], v1[1], a0, a1, a2, v13, v24, 1u32, 2u32, a3.wrapping_sub(v14).wrapping_add(v24));
					v29 = v25.wrapping_add(v28);
					v30 = any(&v1);
					if v30 {
						v34 = v24.wrapping_add(1u32);
						if v30 {
							if ((v34 <= v14)) {
								(v24, v25) = (v34, v29);
								continue 'l6;
							} else {
								v22 = v29;
								break 'b3;
							}
						} else {
							v22 = v29;
							break 'b3;
						}
					} else {
						v22 = v29;
						break 'b3;
					}
				}
			} else {
				v22 = v19;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `ch_pv_arity`, called.
pub(super) unsafe extern "C" fn i173e549ec72518a2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: i64;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v32: u32;
	let mut v33: u32;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v18 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2 as u64)) as *const i64).read_unaligned();
		v21 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v23 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v25 = ceq_r(a3, splat(4294967294u32 as u32));
		v26 = and_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v32 = (((a1.wrapping_add(((v18.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32.count_ones() as u32);
			(v36, v37) = (v26, v33);
			break 'b3;
		} else {
			(v36, v37) = (v6, v9);
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = i11cc589849c82c76(cx, fp.wrapping_add(10240), v38[0], v38[1], a0, a1, a2, a3[0], a3[1]);
				v43 = cne_r(v41, splat(4294967295u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add_r(v41, splat(12u32 as u32));
					v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
					v55 = bsl_r(v44, add_r(v53, splat(1u32 as u32)), splat(v37 as u32));
					v56 = orr_r(v36, v44);
					(v59, v60) = (v56, v55);
					break 'b9;
				} else {
					(v59, v60) = (v36, splat(v37 as u32));
					break 'b9;
				}
			}
			v61 = bic_r(v38, v59);
			v62 = any(&v61);
			if v62 {
				v64 = i267563597462cdb0(cx, fp.wrapping_add(17920), v61[0], v61[1], a0, v23, a3[0], a3[1], 2u32);
				v65 = i267563597462cdb0(cx, fp.wrapping_add(17920), v61[0], v61[1], a0, v23, a3[0], a3[1], 3u32);
				v66 = i2ac152a7f75ad964(cx, fp.wrapping_add(10240), v61[0], v61[1], a0, v19, v21, v64[0], v64[1], v64[2], v64[3], v65[0], v65[1], v65[2], v65[3]);
				v67 = bsl_r(v61, v66, v60);
				v48 = v67;
				break 'b8;
			} else {
				v48 = v60;
				break 'b8;
			}
		} else {
			v48 = splat(v37 as u32);
			break 'b8;
		}
	}
	return v48;
}

/// `runs_first`, called.
pub(super) unsafe extern "C" fn i175a93d83d603dbc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v19: u32;
	let mut v23: u32;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(((v13.wrapping_add(4u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const u32).read_unaligned();
	v23 = (if true { AtomicU32::from_ptr((v11.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v23 == a1.wrapping_add(1u32)));
}

/// `wv_room_entry`, called.
pub(super) unsafe extern "C" fn i177b73d00632dc27(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u64, a5: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v50: bool;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	'b3: {
		v3 = k;
		v19 = a1.wrapping_add(324u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v27.wrapping_shr(28u32 as u32) != 9u32)) {
			v50 = false;
			break 'b3;
		} else {
			if ((((v27 & 268435455u32)) == 0u32)) {
				v50 = false;
				break 'b3;
			} else {
				v36 = (((v19 as u64)) as *const u32).read_unaligned();
				v43 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v44 = ib7895ca422e7f5ad(cx, fp.wrapping_add(2560), v3[0], v3[1], a0, v43, a3);
				v47 = (((a0.wrapping_add(((v44 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 != 9u32)) {
					v50 = false;
					break 'b3;
				} else {
					v55 = a0.wrapping_add(((v44.wrapping_add(24u32) as u64)));
					v56 = (((v55 as u64)) as *const u32).read_unaligned();
					if ((v56 == 4294967295u32)) {
						v50 = false;
						break 'b3;
					} else {
						v60 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v60);
						v62 = (((a4 as u64)) as *const u32).read_unaligned();
						v63 = 4u32.wrapping_add(v62);
						v64 = (((v19 as u64)) as *const u32).read_unaligned();
						v71 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v64.wrapping_mul(a2).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
						(((a5 as u64)) as *mut u32).write_unaligned(v71);
						v50 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v50;
}

/// `consolidate_sort`'s chunk of every lane.
pub(super) unsafe fn i177fccdb17fe9452(cx: Cx) {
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
	ibdb63c21214fac82(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `rr_leaf`, called.
pub(super) unsafe extern "C" fn i179e9c9c8a044462(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = iadc5f49ef82fe548(cx, fp.wrapping_add(2048), v0[0], v0[1], a0, a1[0], a1[1]);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(40u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = i21e7a9853a6c7fb3(cx, fp.wrapping_add(1024), v13[0], v13[1], v17, v18, v19, a1[0], a1[1]);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `ukl_stc_window`, called.
pub(super) unsafe extern "C" fn i17a7ca81ab5cd051(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u32) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `rel_claim_rows`, called.
pub(super) unsafe extern "C" fn i17bc000bf1744d71(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v27: bool;
	let mut v28: u32;
	let mut v32: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v40: i64;
	let mut v43: i32;
	let mut v47: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v85: bool;
	let mut v214: u64;
	let mut v215: u32;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v96: u64;
	let mut v191: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v194: u32;
	let mut v198: u64;
	let mut v200: u64;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v104: u32;
	let mut v108: u32;
	let mut v110: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v180: u64;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v127: bool;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v134: u32;
	let mut v161: u32;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v150: u32;
	let mut v154: u64;
	let mut v155: R<4>;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v27 = false;
		v28 = a3.wrapping_add(40u32);
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v37 = v28.wrapping_add(24u32);
		v40 = (((v37 & ((!7u32)))) as i64);
		v43 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const i32).read_unaligned();
		v47 = (v40.wrapping_add((((v43 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v50 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		v52 = v51.checked_div(4u32).unwrap_or(0);
		v55 = 1u64.wrapping_shl(((v52 as u64)) as u32).wrapping_sub(1u64);
		v56 = (v32 as u64);
		v57 = v55.wrapping_shl(v56 as u32);
		v59 = (v51.checked_rem(4u32).unwrap_or(0) as u64);
		v65 = v57.wrapping_add(v59.wrapping_mul(1u64.wrapping_shl(((v32.wrapping_add(v52).wrapping_sub(2u32) as u64)) as u32)));
		v66 = (a4 as u64);
		if ((v65 < v66)) {
			(v69, v70, v71, v72) = (v4, v51, splat(if v27 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b9: {
					if ((v70 >= 96u32)) {
						v82 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v71);
						v83 = orr_r(v72, v69);
						(v87, v88) = (v83, v82);
						break 'b9;
					} else {
						v85 = any(&v69);
						if v85 {
							'b21: {
								v96 = 1u64.wrapping_shl(((v32.wrapping_add(v70.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32);
								if v85 {
									if ((0u32 < v36)) {
										(v99, v100, v101, v102) = (v69, 0u32, v71, v72);
										'l24: loop {
											'b29: {
												v104 = v47.wrapping_add(v100.wrapping_mul(776u32));
												v108 = (((base_on(&v99, (a0.wrapping_add(((v104.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v110 = v96.wrapping_mul(((v108 as u64)));
												if ((v110 > ((4292870144u32 as u64)))) {
													v124 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v101);
													v125 = orr_r(v102, v99);
													(v129, v130) = (v125, v124);
													break 'b29;
												} else {
													v127 = any(&v99);
													if v127 {
														'b38: {
															v134 = (v110 as u32);
															if ((v134 >= 16384u32)) {
																v140 = 16384u32;
																break 'b38;
															} else {
																v140 = 64u32;
																break 'b38;
															}
														}
														v141 = i9ce5389d0255dcc9(cx, fp.wrapping_add(4608), v99[0], v99[1], a1, a2, v134, v140);
														v143 = ceq_r(v141, splat(4294967295u32 as u32));
														v144 = and_r(v99, v143);
														v145 = bsl_r(v144, splat(if false { u32::MAX } else { 0 }), v101);
														v146 = orr_r(v102, v144);
														v147 = bic_r(v99, v146);
														v148 = any(&v147);
														if v148 {
															v150 = v104.wrapping_add(8u32);
															v154 = a0.wrapping_add(((v150.wrapping_add(8u32.wrapping_mul(v70)) as u64)));
															v155 = cat_w(v141, R([vdupq_n_u32(0); 2]));
															(((v154 as u64)) as *mut i64).write_unaligned((l64(sub64(v155, splat64(((v104 as i64)) as u64)))[last(&v147)] as i64));
															(v129, v130) = (v146, v145);
															break 'b29;
														} else {
															(v129, v130) = (v146, v145);
															break 'b29;
														}
													} else {
														(v129, v130) = (v102, v101);
														break 'b29;
													}
												}
											}
											v131 = bic_r(v99, v129);
											v132 = any(&v131);
											if v132 {
												v161 = v100.wrapping_add(1u32);
												if v132 {
													if ((v161 < v36)) {
														(v99, v100, v101, v102) = (v131, v161, v130, v129);
														continue 'l24;
													} else {
														(v114, v115) = (v129, v130);
														break 'b21;
													}
												} else {
													(v114, v115) = (v129, v130);
													break 'b21;
												}
											} else {
												(v114, v115) = (v129, v130);
												break 'b21;
											}
										}
									} else {
										(v114, v115) = (v72, v71);
										break 'b21;
									}
								} else {
									(v114, v115) = (v72, v71);
									break 'b21;
								}
							}
							v116 = bic_r(v69, v114);
							v117 = any(&v116);
							if v117 {
								v169 = v70.wrapping_add(1u32);
								(((v50 as u64)) as *mut u32).write_unaligned(v169);
								v173 = a0.wrapping_add(((v28.wrapping_add(4u32) as u64)));
								v174 = v169.checked_div(4u32).unwrap_or(0);
								v178 = 1u64.wrapping_shl(((v174 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v56 as u32);
								v180 = (v169.checked_rem(4u32).unwrap_or(0) as u64);
								(((v173 as u64)) as *mut u32).write_unaligned(((v178.wrapping_add(v180.wrapping_mul(1u64.wrapping_shl(((v32.wrapping_add(v174).wrapping_sub(2u32) as u64)) as u32))) as u32)));
								(v87, v88) = (v114, v115);
								break 'b9;
							} else {
								(v87, v88) = (v114, v115);
								break 'b9;
							}
						} else {
							(v87, v88) = (v72, v71);
							break 'b9;
						}
					}
				}
				v89 = bic_r(v69, v87);
				v90 = any(&v89);
				if v90 {
					v191 = v70.wrapping_add(1u32);
					if v90 {
						v194 = v191.checked_div(4u32).unwrap_or(0);
						v198 = 1u64.wrapping_shl(((v194 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v56 as u32);
						v200 = (v191.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v198.wrapping_add(v200.wrapping_mul(1u64.wrapping_shl(((v32.wrapping_add(v194).wrapping_sub(2u32) as u64)) as u32))) < v66)) {
							(v69, v70, v71, v72) = (v89, v191, v88, v87);
							continue 'l3;
						} else {
							(v75, v76) = (v87, v88);
							break 'b4;
						}
					} else {
						(v75, v76) = (v87, v88);
						break 'b4;
					}
				} else {
					(v75, v76) = (v87, v88);
					break 'b4;
				}
			}
		} else {
			(v75, v76) = (v14, splat(if v27 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v77 = bic_r(v4, v75);
		v78 = any(&v77);
		if v78 {
			v214 = a0.wrapping_add(((v28.wrapping_add(0u32) as u64)));
			v215 = (((v214 as u64)) as *const u32).read_unaligned();
			(((v214 as u64)) as *mut u32).write_unaligned(v215.wrapping_add(a4));
			v218 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v76);
			v221 = v218;
			break 'b12;
		} else {
			v221 = v76;
			break 'b12;
		}
	}
	return v221;
}

/// `ch_arity`, called.
pub(super) unsafe extern "C" fn i17feb19dd151e172(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v60: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v61: R<2>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla((fp as u64).wrapping_add(8192), 384);
					v31 = lda_u32(v18, v23);
					v32 = fla((fp as u64).wrapping_add(20480), 384);
					v33 = (l64(a0)[first(&v23) & 7] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words2(v31)[first(&v23) & 7] as u32);
						v41 = (fp as u64).wrapping_add(20480);
						v42 = (fp as u64).wrapping_add(65536);
						i1d7a63ac702823ed(cx, fp.wrapping_add(33792), v23[0], v23[1], a0[0], a0[1], a0[2], a0[3], v40, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v41.wrapping_sub(v42));
						break 'b8;
					} else {
						v46 = (words2(v31)[first(&v23) & 7] as u32);
						v47 = (fp as u64).wrapping_add(20480);
						v48 = (fp as u64).wrapping_add(65536);
						i2b9ec4c6a092bf0a(cx, fp.wrapping_add(33792), v23[0], v23[1], v33, v46, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v47.wrapping_sub(v48));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v23, 384);
				v53 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v23[0], v23[1], v30[0], v30[1], v30[2], v30[3]);
				(v55, v56, v57) = (v23, v53, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v58 = any(&v55);
						if v58 {
							v64 = cne_r(v56, splat(4294967295u32 as u32));
							v65 = and_r(v55, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v18, v65);
									v70 = { let c0: R<2> = splat(2u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(33792), v65[0], v65[1], a0[0], a0[1], a0[2], a0[3], v69[0], v69[1], v56[0], v56[1], c0[0], c0[1]) };
									v71 = eq64(v70, a3);
									v72 = v71;
									v73 = and_r(v65, v72);
									v74 = any(&v73);
									if v74 {
										v77 = lda_u32(v18, v73);
										v78 = { let c0: R<2> = splat(3u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(33792), v73[0], v73[1], a0[0], a0[1], a0[2], a0[3], v77[0], v77[1], v56[0], v56[1], c0[0], c0[1]) };
										v80 = bsl_r(v73, eq64(v78, a4), v71);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v71;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v65, v84);
								v87 = bsl_r(v85, add_r(v57, splat(1u32 as u32)), v57);
								v88 = bic_r(v65, v22);
								v89 = any(&v88);
								if v89 {
									v91 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v88[0], v88[1], v30[0], v30[1], v30[2], v30[3]);
									(v55, v56, v57) = (v88, v91, v87);
									continue 'l9;
								} else {
									v60 = v87;
									break 'b14;
								}
							} else {
								v60 = v57;
								break 'b14;
							}
						} else {
							v60 = v57;
							break 'b14;
						}
					}
					v61 = bsl_r(v23, v60, splat(0u32 as u32));
					v28 = v61;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i575ab57b8a03babc(cx, fp.wrapping_add(0), v0[0], v0[1], v12, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3]);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wv_own_set_chain`, called.
pub(super) unsafe extern "C" fn i1826bb29de0b1e65(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32_o(add64(v29, splat64(324u64 as u64)), v3);
				v38 = lda_u32_o(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v3);
				v41 = lda_u64(v39, v3);
				v42 = lda_u64(v39, v3);
				v44 = lda_u32_o(add64(v42, splat64(520u64 as u64)), v3);
				v49 = lda_u32_o(add64(v42, cat_w(add_r(v44, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v3);
				v53 = lda_u32_o(add64(v41, cat_w(add_r(v49, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v54 = i9d3c8b40de9f304e(cx, fp.wrapping_add(11264), v3[0], v3[1], v40[0], v40[1], v40[2], v40[3], v38[0], v38[1], v53[0], v53[1]);
				v55 = lda_u64(v39, v3);
				v58 = lda_u32_o(add64(v55, cat_w(v54, R([vdupq_n_u32(0); 2]))), v3);
				v59 = cne_r(v58, splat(6u32 as u32));
				v60 = v59;
				v61 = bic_r(v3, v60);
				v62 = any(&v61);
				if v62 {
					v68 = lda_u64(v39, v61);
					v72 = lda_u32_o(add64(v68, cat_w(add_r(v54, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
					v75 = bsl_r(v61, cne_r(and_r(v72, splat(16777216u32 as u32)), splat(0u32 as u32)), v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = v78;
			v80 = and_r(v3, v79);
			v81 = bic_r(v3, v80);
			v82 = any(&v81);
			if v82 {
				'b11: {
					v84 = add64(a0, splat64(184u64 as u64));
					v85 = lda_u64(v84, v81);
					v86 = lda_u64(v39, v81);
					v90 = lda_u32_o(add64(v86, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v81);
					v91 = id283bf94ed8b0df3(cx, fp.wrapping_add(11264), v81[0], v81[1], v85[0], v85[1], v85[2], v85[3], v90[0], v90[1]);
					v93 = ceq_r(v91, splat(4294967295u32 as u32));
					v94 = bic_r(v81, v93);
					v95 = any(&v94);
					if v95 {
						v98 = lda_u64(v84, v94);
						v100 = { let c0: R<4> = add64(a0, splat64(200u64 as u64)); iffb9066a4485eb9e(cx, fp.wrapping_add(11264), v94[0], v94[1], v98[0], v98[1], v98[2], v98[3], c0[0], c0[1], c0[2], c0[3], v91[0], v91[1]) };
						v101 = bsl_r(v94, v100, splat(4294967295u32 as u32));
						v104 = v101;
						break 'b11;
					} else {
						v104 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v105 = cne_r(v104, splat(4294967295u32 as u32));
					v106 = v105;
					v107 = and_r(v81, v106);
					v108 = any(&v107);
					if v108 {
						v110 = lda_u64(v84, v107);
						v112 = lda_u32(add64(a0, splat64(236u64 as u64)), v107);
						v114 = add_r(mul_r(v112, splat(8u32 as u32)), v104);
						v116 = lda_u32_o(add64(v110, splat64(324u64 as u64)), v107);
						v122 = lda_u32_o(add64(v110, cat_w(add_r(add_r(v116, mul_r(splat(128u32 as u32), v114)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
						v124 = bsl_r(v107, cne_r(v122, splat(0u32 as u32)), v105);
						v127 = v124;
						break 'b14;
					} else {
						v127 = v105;
						break 'b14;
					}
				}
				v128 = bsl_r(v81, v127, splat(if false { u32::MAX } else { 0 }));
				v66 = v128;
				break 'b5;
			} else {
				v66 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v64 = i0717ed94535b3aed(cx, fp.wrapping_add(0), v3[0], v3[1], v21, a1[0], a1[1]);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `scan_marked`, called.
pub(super) unsafe extern "C" fn i182797871c794526(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v2 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v24 = lo::<2, 4>(add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v19.0[r], vdupq_n_s32(-1)); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2])))));
			v25 = and_r(v19, splat(1));
			v27 = add_r(v24, mul_r(splat(4u32 as u32), v25));
			v30 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v27), 1);
			v32 = ceq_r(v25, splat(1u32 as u32));
			v33 = bic_r(v16, v32);
			v34 = ceq_r(v30, splat(4294967295u32 as u32));
			v35 = and_r(v34, splat(1));
			v41 = bsl_r(v16, cne_r(bsl_r(v33, and_r(orr_r(v34, ceq_r(v30, splat(4294967294u32 as u32))), splat(1)), v35), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v44 = v41;
			break 'b3;
		} else {
			v44 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v44;
}

/// `unheld_one`, called.
pub(super) unsafe extern "C" fn i18a6d2660051064d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v104: R<4>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v20 = i76c490512e11d849(cx, fp.wrapping_add(9216), v4[0], v4[1], a0, a1, a2[0], a2[1]);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i267563597462cdb0(cx, fp.wrapping_add(9216), v24[0], v24[1], a0, a1, a2[0], a2[1], a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
								v58 = { let c0: R<2> = splat(0u32 as u32); i65ce8190af5c00ec(cx, fp.wrapping_add(9216), v52[0], v52[1], a3, v57[0], v57[1], c0[0], c0[1]) };
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = lda_u32(add64(splat64(a3 as u64), add64(splat64(v66 as u64), mul64(splat64(4u64 as u64), cat_w(v57, R([vdupq_n_u32(0); 2]))))), v61);
									v74 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = i267563597462cdb0(cx, fp.wrapping_add(9216), v47[0], v47[1], a0, a1, a2[0], a2[1], v103);
											ib942ec8444602145(cx, fp.wrapping_add(9216), v47[0], v47[1], a6, a7[0], a7[1], v103, v104[0], v104[1], v104[2], v104[3]);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							sta_u32_o(add64(splat64(a6 as u64), add64(splat64(v108 as u64), mul64(splat64(4u64 as u64), cat_w(a7, R([vdupq_n_u32(0); 2]))))), v47, splat((-1i64 as i32) as u32));
							i905390f6468ad415(cx, fp.wrapping_add(10752), v47[0], v47[1], a6, a7[0], a7[1], (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn i18cf12272d30df2b(cx: Cx) {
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
	i4b5b032333e4171b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `sha_block`, called.
pub(super) unsafe extern "C" fn i191c93b5edd037ae(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v11: R<2>;
	let mut v472: R<4>;
	let mut v473: u64;
	let mut v474: u64;
	let mut v475: R<4>;
	let mut v89: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v169: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v217: u64;
	let mut v219: u64;
	let mut v221: u64;
	let mut v223: u64;
	let mut v225: u64;
	let mut v227: u64;
	let mut v229: u64;
	let mut v231: u64;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v249: u32;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v252: u32;
	let mut v255: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v277: R<4>;
	let mut v279: u64;
	let mut v477: u64;
	let mut v285: u32;
	let mut v293: u32;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v309: u32;
	let mut v312: u64;
	let mut v479: u64;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: u64;
	let mut v481: u64;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: u64;
	let mut v483: u64;
	let mut v344: R<4>;
	let mut v347: u64;
	let mut v485: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v353: u64;
	let mut v487: u64;
	let mut v355: R<2>;
	let mut v377: u32;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v368: R<4>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v374: R<4>;
	let mut v375: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v497: u64;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v464: u32;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	v11 = k;
	v472 = fla((fp as u64).wrapping_add(0), 4);
	v473 = (fp as u64).wrapping_add(0);
	v474 = a0.wrapping_sub(v473);
	v475 = add64(v472, splat64(v474 as u64));
	v89 = 0u32;
	v106 = (fp as u64).wrapping_add(1280);
	core::ptr::write_bytes((v106 as u64) as *mut u8, 0, 256);
	(((v106 as u64)) as *mut u32).write_unaligned(1116352408u32);
	v109 = (fp as u64).wrapping_add(1284);
	(((v109 as u64)) as *mut u32).write_unaligned(1899447441u32);
	v111 = (fp as u64).wrapping_add(1288);
	(((v111 as u64)) as *mut u32).write_unaligned(3049323471u32);
	v113 = (fp as u64).wrapping_add(1292);
	(((v113 as u64)) as *mut u32).write_unaligned(3921009573u32);
	v115 = (fp as u64).wrapping_add(1296);
	(((v115 as u64)) as *mut u32).write_unaligned(961987163u32);
	v117 = (fp as u64).wrapping_add(1300);
	(((v117 as u64)) as *mut u32).write_unaligned(1508970993u32);
	v119 = (fp as u64).wrapping_add(1304);
	(((v119 as u64)) as *mut u32).write_unaligned(2453635748u32);
	v121 = (fp as u64).wrapping_add(1308);
	(((v121 as u64)) as *mut u32).write_unaligned(2870763221u32);
	v123 = (fp as u64).wrapping_add(1312);
	(((v123 as u64)) as *mut u32).write_unaligned(3624381080u32);
	v125 = (fp as u64).wrapping_add(1316);
	(((v125 as u64)) as *mut u32).write_unaligned(310598401u32);
	v127 = (fp as u64).wrapping_add(1320);
	(((v127 as u64)) as *mut u32).write_unaligned(607225278u32);
	v129 = (fp as u64).wrapping_add(1324);
	(((v129 as u64)) as *mut u32).write_unaligned(1426881987u32);
	v131 = (fp as u64).wrapping_add(1328);
	(((v131 as u64)) as *mut u32).write_unaligned(1925078388u32);
	v133 = (fp as u64).wrapping_add(1332);
	(((v133 as u64)) as *mut u32).write_unaligned(2162078206u32);
	v135 = (fp as u64).wrapping_add(1336);
	(((v135 as u64)) as *mut u32).write_unaligned(2614888103u32);
	v137 = (fp as u64).wrapping_add(1340);
	(((v137 as u64)) as *mut u32).write_unaligned(3248222580u32);
	v139 = (fp as u64).wrapping_add(1344);
	(((v139 as u64)) as *mut u32).write_unaligned(3835390401u32);
	v141 = (fp as u64).wrapping_add(1348);
	(((v141 as u64)) as *mut u32).write_unaligned(4022224774u32);
	v143 = (fp as u64).wrapping_add(1352);
	(((v143 as u64)) as *mut u32).write_unaligned(264347078u32);
	v145 = (fp as u64).wrapping_add(1356);
	(((v145 as u64)) as *mut u32).write_unaligned(604807628u32);
	v147 = (fp as u64).wrapping_add(1360);
	(((v147 as u64)) as *mut u32).write_unaligned(770255983u32);
	v149 = (fp as u64).wrapping_add(1364);
	(((v149 as u64)) as *mut u32).write_unaligned(1249150122u32);
	v151 = (fp as u64).wrapping_add(1368);
	(((v151 as u64)) as *mut u32).write_unaligned(1555081692u32);
	v153 = (fp as u64).wrapping_add(1372);
	(((v153 as u64)) as *mut u32).write_unaligned(1996064986u32);
	v155 = (fp as u64).wrapping_add(1376);
	(((v155 as u64)) as *mut u32).write_unaligned(2554220882u32);
	v157 = (fp as u64).wrapping_add(1380);
	(((v157 as u64)) as *mut u32).write_unaligned(2821834349u32);
	v159 = (fp as u64).wrapping_add(1384);
	(((v159 as u64)) as *mut u32).write_unaligned(2952996808u32);
	v161 = (fp as u64).wrapping_add(1388);
	(((v161 as u64)) as *mut u32).write_unaligned(3210313671u32);
	v163 = (fp as u64).wrapping_add(1392);
	(((v163 as u64)) as *mut u32).write_unaligned(3336571891u32);
	v165 = (fp as u64).wrapping_add(1396);
	(((v165 as u64)) as *mut u32).write_unaligned(3584528711u32);
	v167 = (fp as u64).wrapping_add(1400);
	(((v167 as u64)) as *mut u32).write_unaligned(113926993u32);
	v169 = (fp as u64).wrapping_add(1404);
	(((v169 as u64)) as *mut u32).write_unaligned(338241895u32);
	v171 = (fp as u64).wrapping_add(1408);
	(((v171 as u64)) as *mut u32).write_unaligned(666307205u32);
	v173 = (fp as u64).wrapping_add(1412);
	(((v173 as u64)) as *mut u32).write_unaligned(773529912u32);
	v175 = (fp as u64).wrapping_add(1416);
	(((v175 as u64)) as *mut u32).write_unaligned(1294757372u32);
	v177 = (fp as u64).wrapping_add(1420);
	(((v177 as u64)) as *mut u32).write_unaligned(1396182291u32);
	v179 = (fp as u64).wrapping_add(1424);
	(((v179 as u64)) as *mut u32).write_unaligned(1695183700u32);
	v181 = (fp as u64).wrapping_add(1428);
	(((v181 as u64)) as *mut u32).write_unaligned(1986661051u32);
	v183 = (fp as u64).wrapping_add(1432);
	(((v183 as u64)) as *mut u32).write_unaligned(2177026350u32);
	v185 = (fp as u64).wrapping_add(1436);
	(((v185 as u64)) as *mut u32).write_unaligned(2456956037u32);
	v187 = (fp as u64).wrapping_add(1440);
	(((v187 as u64)) as *mut u32).write_unaligned(2730485921u32);
	v189 = (fp as u64).wrapping_add(1444);
	(((v189 as u64)) as *mut u32).write_unaligned(2820302411u32);
	v191 = (fp as u64).wrapping_add(1448);
	(((v191 as u64)) as *mut u32).write_unaligned(3259730800u32);
	v193 = (fp as u64).wrapping_add(1452);
	(((v193 as u64)) as *mut u32).write_unaligned(3345764771u32);
	v195 = (fp as u64).wrapping_add(1456);
	(((v195 as u64)) as *mut u32).write_unaligned(3516065817u32);
	v197 = (fp as u64).wrapping_add(1460);
	(((v197 as u64)) as *mut u32).write_unaligned(3600352804u32);
	v199 = (fp as u64).wrapping_add(1464);
	(((v199 as u64)) as *mut u32).write_unaligned(4094571909u32);
	v201 = (fp as u64).wrapping_add(1468);
	(((v201 as u64)) as *mut u32).write_unaligned(275423344u32);
	v203 = (fp as u64).wrapping_add(1472);
	(((v203 as u64)) as *mut u32).write_unaligned(430227734u32);
	v205 = (fp as u64).wrapping_add(1476);
	(((v205 as u64)) as *mut u32).write_unaligned(506948616u32);
	v207 = (fp as u64).wrapping_add(1480);
	(((v207 as u64)) as *mut u32).write_unaligned(659060556u32);
	v209 = (fp as u64).wrapping_add(1484);
	(((v209 as u64)) as *mut u32).write_unaligned(883997877u32);
	v211 = (fp as u64).wrapping_add(1488);
	(((v211 as u64)) as *mut u32).write_unaligned(958139571u32);
	v213 = (fp as u64).wrapping_add(1492);
	(((v213 as u64)) as *mut u32).write_unaligned(1322822218u32);
	v215 = (fp as u64).wrapping_add(1496);
	(((v215 as u64)) as *mut u32).write_unaligned(1537002063u32);
	v217 = (fp as u64).wrapping_add(1500);
	(((v217 as u64)) as *mut u32).write_unaligned(1747873779u32);
	v219 = (fp as u64).wrapping_add(1504);
	(((v219 as u64)) as *mut u32).write_unaligned(1955562222u32);
	v221 = (fp as u64).wrapping_add(1508);
	(((v221 as u64)) as *mut u32).write_unaligned(2024104815u32);
	v223 = (fp as u64).wrapping_add(1512);
	(((v223 as u64)) as *mut u32).write_unaligned(2227730452u32);
	v225 = (fp as u64).wrapping_add(1516);
	(((v225 as u64)) as *mut u32).write_unaligned(2361852424u32);
	v227 = (fp as u64).wrapping_add(1520);
	(((v227 as u64)) as *mut u32).write_unaligned(2428436474u32);
	v229 = (fp as u64).wrapping_add(1524);
	(((v229 as u64)) as *mut u32).write_unaligned(2756734187u32);
	v231 = (fp as u64).wrapping_add(1528);
	(((v231 as u64)) as *mut u32).write_unaligned(3204031479u32);
	v233 = (fp as u64).wrapping_add(1532);
	(((v233 as u64)) as *mut u32).write_unaligned(3329325298u32);
	(v236, v237) = (0u32, splat(v89 as u32));
	'l1: loop {
		'b5: {
			v238 = any(&v11);
			if v238 {
				(v249, v250, v251) = (0u32, v237, splat(0u32 as u32));
				'l4: loop {
					v252 = 64u32.wrapping_mul(a4);
					v255 = v252.wrapping_add(4u32.wrapping_mul(v236)).wrapping_add(v249);
					v257 = clt_r(splat(v255 as u32), a3);
					v258 = and_r(v11, v257);
					v259 = bic_r(v11, v257);
					v263 = lda_u8(add64(a1, cat_w(add_r(a2, splat(v255 as u32)), R([vdupq_n_u32(0); 2]))), v258);
					v265 = bsl_r(v258, v263, v250);
					v267 = ceq_r(splat(v255 as u32), a3);
					v268 = and_r(v259, v267);
					v269 = bic_r(v259, v267);
					v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(128u32 as u32), v265));
					v273 = orr_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v251.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v271);
					if v238 {
						v285 = v249.wrapping_add(1u32);
						if v238 {
							if ((v285 < 4u32)) {
								(v249, v250, v251) = (v285, v271, v273);
								continue 'l4;
							} else {
								(v275, v276) = (v273, v271);
								break 'b5;
							}
						} else {
							(v275, v276) = (v273, v271);
							break 'b5;
						}
					} else {
						(v275, v276) = (v273, v271);
						break 'b5;
					}
				}
			} else {
				(v275, v276) = (splat(0u32 as u32), v237);
				break 'b5;
			}
		}
		'b14: {
			v277 = fla((fp as u64).wrapping_add(9472), 4);
			v279 = ((v236 as u64)).wrapping_mul(4u64);
			v477 = v279.wrapping_shl(5u64 as u32);
			{ let v = v275; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v477 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v477 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			if v238 {
				v293 = v236.wrapping_add(1u32);
				if v238 {
					if ((v293 < 16u32)) {
						(v236, v237) = (v293, v276);
						continue 'l1;
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		'b21: {
			v242 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(add_r(a3, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
			v245 = ceq_r(splat(a4.wrapping_add(1u32) as u32), v242);
			v246 = and_r(v11, v245);
			v247 = any(&v246);
			if v247 {
				v301 = fla((fp as u64).wrapping_add(11264), 4);
				{ let v = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((29u32 as u32) % 32) as i32))); r += 1; } R(_o) }); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v246, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v304 = fla((fp as u64).wrapping_add(11392), 4);
				{ let v = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11392)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v246, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11392)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v309 = 16u32;
				break 'b21;
			} else {
				v309 = 16u32;
				break 'b21;
			}
		}
		'l21: loop {
			'b26: {
				v312 = ((v309.wrapping_sub(15u32) as u64)).wrapping_mul(4u64);
				v479 = v312.wrapping_shl(5u64 as u32);
				v313 = add64(v277, splat64(v479 as u64));
				v314 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v479 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v315 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v314.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v317 = orr_r(v315, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v314.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v318 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v479 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v319 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v318.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v322 = eor_r(v317, orr_r(v319, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v318.0[r], vdupq_n_s32((((14u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
				v323 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v479 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v325 = eor_r(v322, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v323.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v328 = ((v309.wrapping_sub(2u32) as u64)).wrapping_mul(4u64);
				v481 = v328.wrapping_shl(5u64 as u32);
				v329 = add64(v277, splat64(v481 as u64));
				v330 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v481 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v331 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v330.0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v333 = orr_r(v331, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v330.0[r], vdupq_n_s32((((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v334 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v481 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v335 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v334.0[r], vdupq_n_s32(-(((19u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v338 = eor_r(v333, orr_r(v335, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v334.0[r], vdupq_n_s32((((13u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
				v339 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v481 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v341 = eor_r(v338, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v339.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v343 = ((v309 as u64)).wrapping_mul(4u64);
				v483 = v343.wrapping_shl(5u64 as u32);
				v344 = add64(v277, splat64(v483 as u64));
				v347 = ((v309.wrapping_sub(16u32) as u64)).wrapping_mul(4u64);
				v485 = v347.wrapping_shl(5u64 as u32);
				v349 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v485 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v350 = add_r(v349, v325);
				v353 = ((v309.wrapping_sub(7u32) as u64)).wrapping_mul(4u64);
				v487 = v353.wrapping_shl(5u64 as u32);
				v355 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v487 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(add_r(v350, v355), v341); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v483 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v483 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if v238 {
					v377 = v309.wrapping_add(1u32);
					if v238 {
						if ((v377 < 64u32)) {
							v309 = v377;
							continue 'l21;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					break 'b26;
				}
			}
			v360 = add64(v475, splat64(0u64 as u64));
			v361 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v362 = add64(v475, splat64(128u64 as u64));
			v363 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v364 = add64(v475, splat64(256u64 as u64));
			v365 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v366 = add64(v475, splat64(384u64 as u64));
			v367 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v368 = add64(v475, splat64(512u64 as u64));
			v369 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v370 = add64(v475, splat64(640u64 as u64));
			v371 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v372 = add64(v475, splat64(768u64 as u64));
			v373 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v374 = add64(v475, splat64(896u64 as u64));
			v375 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v369, v371, v373, v375, 0u32, v361, v363, v365, v367);
			'l29: loop {
				'b34: {
					v394 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v396 = orr_r(v394, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32((((26u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v397 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32(-(((11u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v400 = eor_r(v396, orr_r(v397, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32((((21u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					v401 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v404 = eor_r(v400, orr_r(v401, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v385.0[r], vdupq_n_s32((((7u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					v405 = and_r(v385, v386);
					v408 = eor_r(v405, and_r(mvn_r(v385), v387));
					v410 = add_r(add_r(v388, v404), v408);
					v412 = ((v389 as u64)).wrapping_mul(4u64);
					v414 = (((v106.wrapping_add(v412) as u64)) as *const u32).read_unaligned();
					v415 = add_r(v410, splat(v414 as u32));
					v497 = v412.wrapping_shl(5u64 as u32);
					v417 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9472).wrapping_add((v497 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v418 = add_r(v415, v417);
					v419 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v421 = orr_r(v419, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32((((30u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v422 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v425 = eor_r(v421, orr_r(v422, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32((((19u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					v426 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32(-(((22u32 as u32) % 32) as i32))); r += 1; } R(_o) };
					v429 = eor_r(v425, orr_r(v426, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v390.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) })));
					v430 = and_r(v390, v391);
					v432 = eor_r(v430, and_r(v390, v392));
					v434 = eor_r(v432, and_r(v391, v392));
					v435 = add_r(v393, v418);
					v437 = add_r(add_r(v418, v429), v434);
					if v238 {
						v464 = v389.wrapping_add(1u32);
						if v238 {
							if ((v464 < 64u32)) {
								(v385, v386, v387, v388, v389, v390, v391, v392, v393) = (v435, v385, v386, v387, v464, v437, v390, v391, v392);
								continue 'l29;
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
				v439 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v439, v437); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v442 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v442, v390); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v445 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v445, v391); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v448 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v448, v392); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v451 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v451, v435); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v454 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v454, v385); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v457 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v457, v386); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v460 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v460, v387); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v11, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v474 as u64)).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				return ;
			}
		}
	}
}

/// `wave_head_size`'s chunk of every lane.
pub(super) unsafe fn i1939a3434327530c(cx: Cx) {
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
	i365595453160e48c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `k0_pass_stmts_items`'s chunk of every lane.
pub(super) unsafe fn i1966e2cb57fd7b38(cx: Cx) {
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
	i650151bd44b6cce6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

