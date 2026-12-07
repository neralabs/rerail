//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `order_rank_inner`, called.
pub(super) unsafe extern "C" fn i8aed084adc188f02(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v4: R<2>;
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
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(47104);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(30208), v4[0], v4[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v4) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(30208), v4[0], v4[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(30208), v4[0], v4[1], v55);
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
			v97 = and_r(v4, v96);
			v98 = bic_r(v4, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 144);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(44544);
				ifc08821054c945a1(cx, fp.wrapping_add(30208), v98[0], v98[1], v48, v63, v66, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v110 = ifb64803d849ff25c(cx, fp.wrapping_add(30208), v98[0], v98[1], v48, v109);
				v111 = i929e59b8a57ec5cd(cx, fp.wrapping_add(30208), v98[0], v98[1], v101[0], v101[1], v101[2], v101[3]);
				v112 = (((fp as u64).wrapping_add(19968).wrapping_add(108u64).wrapping_add(first(&v98) as u64 * 144)) as *const u32).read_unaligned();
				v113 = i04ca6e5db48131c2(cx, fp.wrapping_add(30208), v98[0], v98[1], v101[0], v101[1], v101[2], v101[3], v112, v89[0], v89[1]);
				v115 = add_r(v111, mul_r(splat(4u32 as u32), v113));
				v117 = add64(splat64(v110 as u64), cat_w(v115, R([vdupq_n_u32(0); 2])));
				v118 = fla((fp as u64).wrapping_add(20012), 144);
				v119 = ld_u32(((fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
				stg_u32_o((0u64.wrapping_add((v110 as u64))) as *mut u8, v115, 1, v98, add_r(v119, v89));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `layer_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i8b1d2dd71dac2fbd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = { let c0: R<2> = sub_r(a1, splat(v20 as u32)); i543c30cebb7cc633(cx, fp.wrapping_add(3584), v2[0], v2[1], v18, c0[0], c0[1], a2[0], a2[1]) };
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i295c02ac955b880b(cx, fp.wrapping_add(5120), v2[0], v2[1], v18, 0u32, a1[0], a1[1], a2[0], a2[1], 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = { let c0: R<2> = sub_r(a1, splat(v20 as u32)); i1d2d5a094af672f4(cx, fp.wrapping_add(3584), v2[0], v2[1], v22, c0[0], c0[1], a2[0], a2[1]) };
					v36 = v44;
					break 'b6;
				} else {
					v47 = { let c0: R<2> = sub_r(a1, splat(v20 as u32)); ia6a05e61aac27a8e(cx, fp.wrapping_add(3584), v2[0], v2[1], v22, c0[0], c0[1], a2[0], a2[1]) };
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `rx_out`, called.
pub(super) unsafe extern "C" fn i8b328d307d66ec36(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v50: bool;
	'b3: {
		v3 = k;
		v13 = ceq_r(a1, splat(92u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v13);
		v16 = any(&v14);
		if v16 {
			(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(1u32);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v15);
	if v22 {
		'b8: {
			v25 = ceq_r(a1, splat(91u32 as u32));
			v26 = and_r(v15, v25);
			v27 = bic_r(v15, v25);
			v28 = any(&v26);
			if v28 {
				(((a0.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(1u32);
				(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(7u32);
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v37 = any(&v27);
		if v37 {
			'b13: {
				v40 = ceq_r(a1, splat(40u32 as u32));
				v41 = and_r(v27, v40);
				v42 = bic_r(v27, v40);
				v43 = any(&v41);
				if v43 {
					(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(2u32);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v50 = any(&v42);
			if v50 {
				(((a0.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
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
}

/// `sk_byte`, called.
pub(super) unsafe extern "C" fn i8b4d71804fbdb45d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u8 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `own_get`, called.
pub(super) unsafe extern "C" fn i8bccaab12ad588a2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v35: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0u32)) {
			v23 = a0.wrapping_add(32u64);
			v25 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), a1));
			v28 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = ic92246e6bfe437bd(cx, fp.wrapping_add(9216), v0[0], v0[1], v23, v28[0], v28[1], a2[0], a2[1]);
			v35 = v29;
			break 'b3;
		} else {
			v32 = i19a1a1ee4ec9dbc9(cx, fp.wrapping_add(10752), v0[0], v0[1], v18, v20.wrapping_add(40u32), a1[0], a1[1], a2[0], a2[1]);
			v33 = v32;
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `seq_val`, called.
pub(super) unsafe extern "C" fn i8bde7405b746c468(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: i64;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	'b5: {
		v1 = k;
		v9 = 0i64;
		v10 = ic5125e3c5d33ba0c(cx, fp.wrapping_add(13824), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v11 = lda_u32(a1, v1);
		v13 = ceq_r(v11, splat(0u32 as u32));
		v14 = and_r(v1, v13);
		v15 = bic_r(v1, v13);
		v16 = any(&v14);
		if v16 {
			'b6: {
				v18 = add64(a1, splat64(8u64 as u64));
				v19 = lda_u32(v18, v14);
				v20 = lda_u32(v18, v14);
				v21 = cge_r(v20, splat(3u32 as u32));
				v22 = v21;
				v23 = and_r(v14, v22);
				v24 = lda_u32(a1, v23);
				v27 = and_r(v21, ceq_r(v24, splat(0u32 as u32)));
				v28 = and_r(v14, v27);
				v29 = bic_r(v14, v27);
				v30 = any(&v28);
				if v30 {
					v37 = lda_u32(add64(a1, splat64(16u64 as u64)), v28);
					v39 = { let c0: R<2> = add_r(v37, a2); let c1: R<2> = splat(0u32 as u32); i57a45018611b37a1(cx, fp.wrapping_add(27648), v28[0], v28[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], c1[0], c1[1]) };
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v44 = { let c0: R<4> = bsl_w(v29, splat64((0i64 as i64) as u64), v42); i44a18dbaaec4d344(cx, fp.wrapping_add(13824), v14[0], v14[1], v19[0], v19[1], v10[0], v10[1], v10[2], v10[3], c0[0], c0[1], c0[2], c0[3]) };
			v33 = v44;
			break 'b5;
		} else {
			v33 = splat64(v9 as u64);
			break 'b5;
		}
	}
	return bsl_w(v15, v10, v33);
}

/// `atoms_find`, called.
pub(super) unsafe extern "C" fn i8beea7e4c9a41d89(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v8, v17);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v50, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = ic30bb2af1d987215(cx, fp.wrapping_add(4096), v3[0], v3[1], a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v50, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v50, v51);
								break 'b4;
							}
						} else {
							(v68, v69) = (v50, v51);
							break 'b4;
						}
					} else {
						(v68, v69) = (v50, v51);
						break 'b4;
					}
				} else {
					(v68, v69) = (v50, v51);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v87 = (v49.wrapping_add(1u32) & v33);
			if v71 {
				(v49, v50, v51) = (v87, v68, v69);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `rl_head`, called.
pub(super) unsafe extern "C" fn i8bf95a65c6be5f55(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `delta_wide_grid`, called.
pub(super) unsafe extern "C" fn i8c11cfb370a22b5b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `clif_t_ld`, called.
pub(super) unsafe extern "C" fn i8c21009365bc61f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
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
		v12 = { let c0: R<4> = add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))); ib168f9092264cb6a(cx, fp.wrapping_add(2048), v2[0], v2[1], a0, c0[0], c0[1], c0[2], c0[3], a3) };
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

/// `docs_of_docs_of_inner`, called.
pub(super) unsafe extern "C" fn i8c2570f902770188(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v14: R<2>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v124: R<2>;
	let mut v121: u32;
	let mut v122: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v137: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v138: R<2>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v407: u64;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: R<4>;
	let mut v204: u64;
	let mut v208: R<2>;
	let mut v419: u64;
	let mut v421: R<2>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v224: u32;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: u32;
	let mut v225: R<4>;
	let mut v227: u64;
	let mut v228: R<4>;
	let mut v230: R<4>;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: R<4>;
	let mut v301: u32;
	let mut v243: u32;
	let mut v251: u32;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v253: u64;
	let mut v254: R<4>;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: R<4>;
	let mut v305: R<4>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v269: u32;
	let mut v277: u32;
	let mut v312: u32;
	let mut v313: u32;
	let mut v279: u64;
	let mut v280: R<4>;
	let mut v282: R<4>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v323: R<4>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<4>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v340: R<2>;
	let mut v342: R<4>;
	let mut v343: R<4>;
	let mut v344: R<2>;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<4>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v385: R<2>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v291: u32;
	let mut v394: R<4>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (fp as u64).wrapping_add(8704);
	v72 = (fp as u64).wrapping_add(44544);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(27648), v14[0], v14[1], v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(8704), 176);
	v76 = (l64(v75)[first(&v14) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = i21caf6f2fed31640(cx, fp.wrapping_add(27648), v14[0], v14[1], a29);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = i7ae4700ab417ae6a(cx, fp.wrapping_add(27648), v14[0], v14[1], v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v69) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = a29.wrapping_sub(v82);
			v100 = ceq_r(a30, splat(0u32 as u32));
			v101 = and_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v104 = a27.wrapping_add(0u64);
					v109 = (((v96.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = (v98 >= v109);
					if v110 {
						v124 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v121 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v122 = (v121 != 0u32);
							if v122 {
								v137 = splat(if v122 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v133 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v135 = bsl_r(v101, splat(if ((v133 != 0u32)) { u32::MAX } else { 0 }), splat(if v122 { u32::MAX } else { 0 }));
								v137 = v135;
								break 'b13;
							}
						}
						v138 = bsl_r(v101, v137, splat(if v110 { u32::MAX } else { 0 }));
						v124 = v138;
						break 'b8;
					}
				}
				v125 = v124;
				v126 = bic_r(v101, v125);
				v128 = (words2(bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)))[first(&v101) & 7] as u32);
				(((v104 as u64)) as *mut u32).write_unaligned(v128);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v115 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v116 = (v115 != 0u32);
		if v116 {
			return ;
		} else {
			'b16: {
				v141 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v89 as u64) as *const u8, (v141 as u64) as *mut u8, 24);
				v144 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v145 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v14[0], v14[1], v71, v144);
				v147 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v14[0], v14[1], v71, v147);
				v149 = (((v141 as u64)) as *const u64).read_unaligned();
				v150 = (v149 as u32);
				v152 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v152 < v154)) {
					v159 = v152;
					break 'b16;
				} else {
					v159 = v154;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v159)) {
					(v162, v163, v164, v165) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v166 = add_r(splat(v162 as u32), a30);
							v167 = clt_r(v166, splat(v159 as u32));
							v168 = v167;
							v169 = and_r(v14, v168);
							v170 = any(&v169);
							if v170 {
								v185 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v186 = mul_r(splat(4u32 as u32), v166);
								v191 = ld_u32((0u64.wrapping_add((v185 as u64)).wrapping_add((v145 as u64))) as *const u8, ix_on(v169, v186), 1);
								v193 = bsl_r(v169, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v191.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v167);
								v196 = v193;
								break 'b25;
							} else {
								v196 = v167;
								break 'b25;
							}
						}
						'b33: {
							v197 = v196;
							v198 = and_r(v14, v197);
							v199 = any(&v198);
							if v199 {
								'b35: {
									v201 = (fp as u64).wrapping_add(21004);
									v202 = (((v201 as u64)) as *const u32).read_unaligned();
									v203 = fla((fp as u64).wrapping_add(24064), 12);
									v204 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v224 = 0u32;
										'l34: loop {
											v225 = fla((fp as u64).wrapping_add(34560), 32);
											v227 = ((v224 as u64)).wrapping_mul(8u64);
											v228 = add64(v225, splat64(v227 as u64));
											v230 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v202.wrapping_add(v224));
											stj_u64(v198, v230, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v227 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v243 = v224.wrapping_add(1u32);
												if v199 {
													if ((v243 < 4u32)) {
														v224 = v243;
														continue 'l34;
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
									} else {
										break 'b35;
									}
								}
								'b46: {
									v233 = fla((fp as u64).wrapping_add(34560), 32);
									v234 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); iaa84ac1219dbdb38(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v233[0], v233[1], v233[2], v233[3], v203[0], v203[1], v203[2], v203[3]) };
									v235 = bsl_r(v198, v234, splat(if false { u32::MAX } else { 0 }));
									v236 = (fp as u64).wrapping_add(21008);
									v237 = (((v236 as u64)) as *const u32).read_unaligned();
									v238 = fla((fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v251 = 0u32;
										'l45: loop {
											v253 = ((v251 as u64)).wrapping_mul(8u64);
											v254 = add64(v233, splat64(v253 as u64));
											v256 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v237.wrapping_add(v251));
											stj_u64(v198, v256, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v253 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v269 = v251.wrapping_add(1u32);
												if v199 {
													if ((v269 < 4u32)) {
														v251 = v269;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v259 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); iaa84ac1219dbdb38(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v233[0], v233[1], v233[2], v233[3], v238[0], v238[1], v238[2], v238[3]) };
									v261 = bsl_r(v198, and_r(v259, v235), splat(if false { u32::MAX } else { 0 }));
									v262 = (fp as u64).wrapping_add(21012);
									v263 = (((v262 as u64)) as *const u32).read_unaligned();
									v264 = fla((fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v277 = 0u32;
										'l58: loop {
											v279 = ((v277 as u64)).wrapping_mul(8u64);
											v280 = add64(v233, splat64(v279 as u64));
											v282 = ie1691c7da75cbff1(cx, fp.wrapping_add(36352), v198[0], v198[1], v145, v166[0], v166[1], v263.wrapping_add(v277));
											stj_u64(v198, v282, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v279 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v291 = v277.wrapping_add(1u32);
												if v199 {
													if ((v291 < 4u32)) {
														v277 = v291;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v285 = { let c0: R<4> = splat64(v204 as u64); let c1: R<2> = splat(v150 as u32); iaa84ac1219dbdb38(cx, fp.wrapping_add(36352), v198[0], v198[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v233[0], v233[1], v233[2], v233[3], v264[0], v264[1], v264[2], v264[3]) };
								v287 = bsl_r(v198, and_r(v285, v261), splat(if false { u32::MAX } else { 0 }));
								v208 = v287;
								break 'b33;
							} else {
								v208 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v209 = v208;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = (fp as u64).wrapping_add(26112);
							v213 = (fp as u64).wrapping_add(30720);
							i7f14204c8602f79f(cx, fp.wrapping_add(27648), v14[0], v14[1], v211[0], v211[1], a30[0], a30[1], a31, a27, v212.wrapping_sub(v213));
							v218 = and_r(v196, ceq_r(v208, R([vdupq_n_u32(0); 2])));
							v219 = bic_r(v14, v218);
							v221 = { let c0: R<2> = bsl_r(v219, splat(4294967295u32 as u32), v166); i1680ec648c3850be(cx, fp.wrapping_add(27648), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
							if ((v221 < v163)) {
								v301 = v221;
								break 'b42;
							} else {
								v301 = v163;
								break 'b42;
							}
						}
						'b55: {
							v302 = and_r(v14, v209);
							v303 = any(&v302);
							if v303 {
								v305 = fla((fp as u64).wrapping_add(25096), 12);
								v306 = ld_u32(((fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v307 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v306.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
								v310 = v307;
								break 'b55;
							} else {
								v310 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v312 = { let c0: R<2> = bsl_r(v210, splat(0u32 as u32), v310); ie37235c5b47f07a6(cx, fp.wrapping_add(27648), v14[0], v14[1], c0[0], c0[1], a30[0], a30[1], a31, a27) };
							v313 = v164.wrapping_add(v312);
							if v303 {
								v315 = fla((fp as u64).wrapping_add(26112), 8);
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v165, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v148 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = ie1691c7da75cbff1(cx, fp.wrapping_add(27648), v302[0], v302[1], v145, v166[0], v166[1], v325);
								{ let i = words2(v321); stj_u64(v302, v326, |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v148 as u64), cat_w(v331, R([vdupq_n_u32(0); 2])));
								v334 = fla((fp as u64).wrapping_add(24064), 12);
								v335 = ld_u32(((fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words2(v331); stj_u64(v302, cat_w(v335, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v148 as u64), cat_w(v340, R([vdupq_n_u32(0); 2])));
								v343 = fla((fp as u64).wrapping_add(24576), 12);
								v344 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words2(v340); stj_u64(v302, cat_w(v344, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v148 as u64), cat_w(v349, R([vdupq_n_u32(0); 2])));
								v352 = fla((fp as u64).wrapping_add(25088), 12);
								v353 = ld_u32(((fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words2(v349); stj_u64(v302, cat_w(v353, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v148 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
								v361 = fla((fp as u64).wrapping_add(24068), 12);
								v362 = ld_u32(((fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words2(v358); stj_u64(v302, cat_w(v362, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v148 as u64), cat_w(v367, R([vdupq_n_u32(0); 2])));
								v370 = fla((fp as u64).wrapping_add(24072), 12);
								v371 = ld_u32(((fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words2(v367); stj_u64(v302, cat_w(v371, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v148 as u64), cat_w(v376, R([vdupq_n_u32(0); 2])));
								v379 = fla((fp as u64).wrapping_add(24580), 12);
								v380 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words2(v376); stj_u64(v302, cat_w(v380, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v148 as u64), cat_w(v385, R([vdupq_n_u32(0); 2])));
								v388 = fla((fp as u64).wrapping_add(24584), 12);
								v389 = ld_u32(((fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words2(v385); stj_u64(v302, cat_w(v389, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v165, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v162.wrapping_add(a31);
							if v397 {
								if ((v399 < v159)) {
									(v162, v163, v164, v165) = (v399, v301, v313, v396);
									continue 'l19;
								} else {
									(v172, v173, v174) = (v301, v396, v313);
									break 'b20;
								}
							} else {
								(v172, v173, v174) = (v301, v396, v313);
								break 'b20;
							}
						} else {
							(v172, v173, v174) = (v301, v396, v313);
							break 'b20;
						}
					}
				} else {
					(v172, v173, v174) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v177 = cne_r(a30, splat(0u32 as u32));
			v178 = and_r(v14, v177);
			v179 = bic_r(v14, v178);
			v180 = any(&v179);
			if v180 {
				'b30: {
					v407 = v148.wrapping_add(336u64);
					if ((v172 != 4294967295u32)) {
						v411 = (fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = i02046eb0ff24ad87(cx, fp.wrapping_add(27648), v179[0], v179[1], v145, v172, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v148.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v173));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 2])))[last(&v179)] as u64));
				v424 = v148.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v173, R([vdupq_n_u32(0); 2])))[last(&v179)] as u64));
				v427 = v148.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v174 as u64)));
				(((v97.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `phase_ixplace`, called.
pub(super) unsafe extern "C" fn i8d2b23c3a772d440(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v7: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v110: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v152: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v144: R<2>;
	let mut v146: R<4>;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v168: R<4>;
	let mut v171: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	let mut v191: R<2>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v150: R<2>;
	v7 = k;
	v27 = add64(a2, splat64(24u64 as u64));
	v28 = lda_u32(v27, v7);
	v29 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v28); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v30 = lda_u32(v27, v7);
	v31 = bsl_r(v7, { let w0 = words2(a4); let w1 = words2(v30); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
	v32 = lda_u32(a2, v7);
	v34 = cge_r(v29, v32);
	v35 = and_r(v7, v34);
	v36 = bic_r(v7, v35);
	v37 = any(&v36);
	if v37 {
		'b7: {
			v39 = i4f9071272bdb08ca(cx, fp.wrapping_add(15360), v36[0], v36[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v29[0], v29[1]);
			v40 = lda_u64(a1, v36);
			v45 = lda_u32_o(add64(v40, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v36);
			v47 = lda_u32(add64(a2, splat64(4u64 as u64)), v36);
			v49 = cge_r(v29, v47);
			v50 = and_r(v36, v49);
			v51 = any(&v50);
			if v51 {
				'b8: {
					v54 = lda_u32(v27, v50);
					v55 = bsl_r(v50, { let w0 = words2(v45); let w1 = words2(v54); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
					v56 = add_r(v39, splat(40u32 as u32));
					v59 = cat_w(and_r(v56, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v62 = lda_u32_o(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 2]))), v50);
					v66 = lo::<2, 4>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))));
					v70 = add64(a0, cat_w(add_r(v66, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2])));
					v72 = lda_u32(add64(a2, splat64(28u64 as u64)), v50);
					sta_u32_o(v70, v50, add_r(v72, v55));
					v75 = add_r(v39, splat(72u32 as u32));
					v79 = lda_u32_o(add64(a0, cat_w(add_r(v75, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
					v81 = cne_r(v79, splat(0u32 as u32));
					v82 = and_r(v50, v81);
					v83 = any(&v82);
					if v83 {
						v92 = cat_w(and_r(v75, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v95 = lda_u32_o(add64(a0, cat_w(v75, R([vdupq_n_u32(0); 2]))), v82);
						v101 = add64(a0, cat_w((lo::<2, 4>(add64(v92, mul64(sx64(v95), splat64((1i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v103 = add64(v101, cat_w(v31, R([vdupq_n_u32(0); 2])));
						v105 = { let c0: R<4> = add64(a2, splat64(40u64 as u64)); ic2d89334c54b42f7(cx, fp.wrapping_add(15360), v82[0], v82[1], c0[0], c0[1], c0[2], c0[3], v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v39[0], v39[1]) };
						sta_u8_o(v103, v82, and_r(v105, splat(0xff)));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b15: {
					v110 = add_r(v39, splat(56u32 as u32));
					v114 = lda_u32_o(add64(a0, cat_w(add_r(v110, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v50);
					v115 = cne_r(v114, splat(0u32 as u32));
					v116 = v115;
					v117 = and_r(v50, v116);
					v121 = and_r(v115, ceq_r(and_r(v31, splat(63)), splat(0u32 as u32)));
					v122 = and_r(v50, v121);
					v123 = any(&v122);
					if v123 {
						v127 = cat_w(and_r(v110, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
						v130 = lda_u32_o(add64(a0, cat_w(v110, R([vdupq_n_u32(0); 2]))), v122);
						v134 = lo::<2, 4>(add64(v127, mul64(sx64(v130), splat64((8i64 as i64) as u64))));
						v139 = add64(a0, cat_w(add_r(v134, mul_r(splat(8u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v31.0[r], vdupq_n_s32(-6)); r += 1; } R(_o) }))), R([vdupq_n_u32(0); 2])));
						v140 = add64(a2, splat64(40u64 as u64));
						v144 = lda_u16_o(add64(add64(a0, cat_w(v39, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64)), v122);
						v146 = i57a45018611b37a1(cx, fp.wrapping_add(15360), v122[0], v122[1], v140[0], v140[1], v140[2], v140[3], v55[0], v55[1], v144[0], v144[1]);
						sta_u64_o(v139, v122, v146);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v150 = orr_r(v35, v50);
				v86 = v150;
				break 'b7;
			} else {
				v86 = v35;
				break 'b7;
			}
		}
		v87 = bic_r(v36, v86);
		v88 = any(&v87);
		if v88 {
			v152 = i4f9071272bdb08ca(cx, fp.wrapping_add(25600), v87[0], v87[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v29[0], v29[1]);
			v156 = lda_u32_o(add64(a0, cat_w(add_r(v152, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v87);
			v158 = cne_r(v156, splat(0u32 as u32));
			v159 = and_r(v87, v158);
			v160 = orr_r(v86, v159);
			v161 = bic_r(v87, v160);
			v162 = any(&v161);
			if v162 {
				v165 = add_r(v39, splat(40u32 as u32));
				v166 = (!3u32);
				v168 = cat_w(and_r(v165, splat(v166 as u32)), R([vdupq_n_u32(0); 2]));
				v171 = lda_u32_o(add64(a0, cat_w(v165, R([vdupq_n_u32(0); 2]))), v161);
				v175 = lo::<2, 4>(add64(v168, mul64(sx64(v171), splat64((4i64 as i64) as u64))));
				v176 = mul_r(splat(4u32 as u32), v31);
				v179 = add64(a0, cat_w(add_r(v175, v176), R([vdupq_n_u32(0); 2])));
				v181 = lda_u32(add64(a2, splat64(28u64 as u64)), v161);
				v182 = lda_u32(v27, v161);
				sta_u32_o(v179, v161, add_r(v181, bsl_r(v161, { let w0 = words2(v45); let w1 = words2(v182); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]))));
				v186 = add_r(v39, splat(48u32 as u32));
				v188 = cat_w(and_r(v186, splat(v166 as u32)), R([vdupq_n_u32(0); 2]));
				v191 = lda_u32_o(add64(a0, cat_w(v186, R([vdupq_n_u32(0); 2]))), v161);
				v198 = add64(a0, cat_w(add_r((lo::<2, 4>(add64(v188, mul64(sx64(v191), splat64((4i64 as i64) as u64))))), v176), R([vdupq_n_u32(0); 2])));
				v199 = lda_u64(a1, v161);
				v201 = lda_u32(add64(a1, splat64(20u64 as u64)), v161);
				v206 = lda_u64_o(add64(v199, cat_w(add_r(v201, mul_r(splat(8u32 as u32), v45)), R([vdupq_n_u32(0); 2]))), v161);
				v208 = lo::<2, 4>(shr64(v206, (32u64 as u32) % 64));
				sta_u32_o(v198, v161, and_r(v208, splat(((!1u32)) as u32)));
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
}

/// `wv_xown`, called.
pub(super) unsafe extern "C" fn i8d5139290f0c9ec3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v16 = add_r(a2, splat(4u32 as u32));
		v19 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v16), 1);
		v20 = i05ad92b8f2721b41(cx, fp.wrapping_add(10240), v0[0], v0[1], v13, v19[0], v19[1]);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = add_r(a2, splat(12u32 as u32));
			v29 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v23, v26), 1);
			v33 = bsl_r(v23, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v29.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v21;
			break 'b3;
		}
	}
	'b6: {
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			v42 = i2dd86d2bc222c0dc(cx, fp.wrapping_add(10240), v38[0], v38[1], v13, a0.wrapping_add(200u64), v20[0], v20[1]);
			v44 = bsl_r(v38, cne_r(v42, splat(4294967295u32 as u32)), v36);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v36;
			break 'b6;
		}
	}
	return v47;
}

/// `rr_of`, called.
pub(super) unsafe extern "C" fn i8d5349478961d439(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5: u64, a6: u64, a7: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 176);
	stj_u64(v1, add64(splat64(a0 as u64), a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 176)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 176);
	stj_u64(v1, add64(splat64(a2 as u64), a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 176)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 176);
	stj_u64(v1, splat64(a5 as u64), |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 176)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 176);
	stj_u64(v1, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 176)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 176)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 176);
	{ let c0: R<4> = add64(v11, splat64(40u64 as u64)); ib6d159866352ad90(cx, fp.wrapping_add(13312), v1[0], v1[1], v25[0], v25[1], v25[2], v25[3], a4[0], a4[1], a4[2], a4[3], c0[0], c0[1], c0[2], c0[3]) };
	v28 = fla((fp as u64).wrapping_add(7680), 176);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 176);
	return ;
}

/// `same_cols`, called.
pub(super) unsafe extern "C" fn i8d6b69e3491b29b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i56aa21fd85eda3c0(cx, fp.wrapping_add(7680), v15[0], v15[1], a0, a1, a2[0], a2[1], v16);
				v20 = ie1691c7da75cbff1(cx, fp.wrapping_add(7680), v15[0], v15[1], a3, a4[0], a4[1], v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `po_entry`, called.
pub(super) unsafe extern "C" fn i8d73f97829e563b3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v40: R<2>;
	let mut v45: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v47: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v83: u32;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v93: R<2>;
	let mut v95: R<4>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	'b4: {
		v1 = k;
		v106 = fla((fp as u64).wrapping_add(0), 4);
		v107 = (fp as u64).wrapping_add(0);
		v108 = a3.wrapping_sub(v107);
		v109 = add64(v106, splat64(v108 as u64));
		v110 = fla((fp as u64).wrapping_add(0), 4);
		v111 = (fp as u64).wrapping_add(0);
		v112 = a4.wrapping_sub(v111);
		v113 = add64(v110, splat64(v112 as u64));
		v19 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
		v20 = i283a9f69ad0dd465(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v21 = { let c0: R<2> = splat(5u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1], v20[0], v20[1], c0[0], c0[1]) };
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v108 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v108 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v112 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v112 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v24 = lda_u64(a1, v1);
		v25 = i2e8ae89531b71bba(cx, fp.wrapping_add(11776), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v26 = i6e568d29ed083069(cx, fp.wrapping_add(11776), v1[0], v1[1], v24[0], v24[1], v24[2], v24[3], v21[0], v21[1], v21[2], v21[3], v25[0], v25[1]);
		v28 = cne_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v1, v28);
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = lo::<2, 4>(v21);
			v34 = add64(a1, splat64(8u64 as u64));
			v35 = lda_u64(v34, v30);
			v37 = lda_u32_o(add64(v35, splat64(320u64 as u64)), v30);
			(v42, v43, v44) = (v30, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v55 = clt_r(splat(v43 as u32), v37);
						v58 = and_r(v55, ceq_r(v44, splat(4294967295u32 as u32)));
						v59 = and_r(v42, v58);
						v60 = any(&v59);
						if v60 {
							v63 = cne_r(v33, splat(0u32 as u32));
							v64 = v63;
							v65 = and_r(v59, v64);
							v66 = lda_u64(v34, v65);
							v73 = lda_u32(add64(v66, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v43).wrapping_add(0u32))) as u64)) as u64)), v65);
							v76 = and_r(v63, ceq_r(v73, v33));
							v77 = and_r(v59, v76);
							v78 = bsl_r(v77, splat(v43 as u32), v44);
							v79 = bic_r(v59, v29);
							v80 = any(&v79);
							if v80 {
								v83 = v43.wrapping_add(1u32);
								(v42, v43, v44) = (v79, v83, v78);
								continue 'l3;
							} else {
								v47 = v78;
								break 'b9;
							}
						} else {
							v47 = v44;
							break 'b9;
						}
					} else {
						v47 = v44;
						break 'b9;
					}
				}
				v49 = ceq_r(v47, splat(4294967295u32 as u32));
				v50 = and_r(v30, v49);
				v51 = orr_r(v29, v50);
				v52 = bic_r(v30, v51);
				v53 = any(&v52);
				if v53 {
					v86 = lda_u64(v34, v52);
					v87 = mul_r(splat(8u32 as u32), v47);
					v93 = lda_u32_o(add64(v86, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v87, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
					{ let v = v93; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v112 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v52, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v112 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v95 = lda_u64(v34, v52);
					v101 = lda_u32_o(add64(v95, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v87, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
					{ let v = v101; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v108 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v52, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v108 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v103 = bsl_r(v52, v47, splat(4294967295u32 as u32));
					v40 = v103;
					break 'b4;
				} else {
					v40 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v40;
}

/// `rr_string`, called.
pub(super) unsafe extern "C" fn i8dc546719934a267(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	'b5: {
		v2 = k;
		v14 = (l64(a0)[first(&v2) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v2, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla((fp as u64).wrapping_add(1536), 24);
				v26 = any(&v17);
				if v26 {
					v32 = (fp as u64).wrapping_add(1536);
					v33 = (fp as u64).wrapping_add(5120);
					i7005f284b01e153d(cx, fp.wrapping_add(3584), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v32.wrapping_sub(v33));
					break 'b6;
				} else {
					v37 = (fp as u64).wrapping_add(1536);
					v38 = (fp as u64).wrapping_add(5120);
					ia6cc9af71582808e(cx, fp.wrapping_add(3584), v2[0], v2[1], v14, a1[0], a1[1], v37.wrapping_sub(v38));
					break 'b6;
				}
			}
			v43 = ld_u64(((fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v45 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v47 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v48 = i6e8f1f5389b6ed8e(cx, fp.wrapping_add(4608), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
			v50 = cne_r(and_r(v48, splat(65535u32 as u32)), splat(46u32 as u32));
			v53 = orr_r(v50, clt_r(sub_r(v47, v45), splat(2u32 as u32)));
			v54 = v53;
			v55 = bic_r(v2, v54);
			v58 = lda_u8_o(add64(v43, cat_w(v45, R([vdupq_n_u32(0); 2]))), v55);
			v61 = orr_r(v53, cne_r(v58, splat((34i64 as i32) as u32)));
			v62 = v61;
			v63 = bic_r(v2, v62);
			v64 = sub_r(v47, splat(1u32 as u32));
			v67 = lda_u8_o(add64(v43, cat_w(v64, R([vdupq_n_u32(0); 2]))), v63);
			v71 = orr_r(v61, cne_r(v67, splat((34i64 as i32) as u32)));
			v72 = and_r(v2, v71);
			v73 = bic_r(v2, v72);
			v74 = any(&v73);
			if v74 {
				v76 = fla((fp as u64).wrapping_add(2304), 24);
				zrob((fp as u64).wrapping_add(2304), &v73, 24);
				stj_u64(v73, v43, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 24)) as *mut u8);
				v79 = fla((fp as u64).wrapping_add(2312), 24);
				stj_u32(v73, add_r(v45, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(2312)).wrapping_add(j as u64 * 24)) as *mut u8);
				v82 = fla((fp as u64).wrapping_add(2316), 24);
				stj_u32(v73, v64, |j| (((fp as u64).wrapping_add(2316)).wrapping_add(j as u64 * 24)) as *mut u8);
				v84 = fla((fp as u64).wrapping_add(2320), 24);
				stj_u8(v73, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(2320)).wrapping_add(j as u64 * 24)) as *mut u8);
				cpy(l64(a2), at((fp as u64).wrapping_add(2304), iota(0), 24), &v73, 24);
				v87 = ibf9b728c505f92e1(cx, fp.wrapping_add(3584), v73[0], v73[1], v76[0], v76[1], v76[2], v76[3]);
				v88 = bsl_r(v73, v87, splat(if false { u32::MAX } else { 0 }));
				v30 = v88;
				break 'b5;
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i62df36d41c8ccea3(cx, fp.wrapping_add(0), v2[0], v2[1], v14, a1[0], a1[1], v18);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `delta_work`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i8de33ad058794304(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v24: R<2>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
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
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `uglycl_gate_run`'s chunk of every lane.
pub(super) unsafe fn i8dee40a23c95db6d(cx: Cx) {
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
	i503bb19ccb4ebff6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `enc_sample`, called.
pub(super) unsafe extern "C" fn i8e8c4980c19c304a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v38: i64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v68: i64;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v115: u32;
	let mut v84: u32;
	let mut v85: i64;
	let mut v86: i64;
	let mut v87: i64;
	let mut v88: u32;
	let mut v89: u64;
	let mut v106: i64;
	let mut v107: i64;
	let mut v108: i64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v111: bool;
	let mut v122: u32;
	let mut v214: u32;
	let mut v125: i64;
	let mut v129: i64;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v140: i64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: i64;
	let mut v158: i64;
	let mut v164: i64;
	let mut v170: i64;
	let mut v172: u64;
	let mut v173: u64;
	let mut v177: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: u64;
	let mut v197: u64;
	let mut v199: bool;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	'b4: {
		v2 = k;
		v30 = a0.wrapping_add(248u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (fp as u64).wrapping_add(12800);
		v33 = (fp as u64).wrapping_add(29696);
		i7405de8000abbf6f(cx, fp.wrapping_add(26112), v2[0], v2[1], v31, a4, v32.wrapping_sub(v33));
		(((v32 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v37 = (fp as u64).wrapping_add(12808);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(((v37 as u64)) as *mut i64).write_unaligned(v38);
		v40 = (fp as u64).wrapping_add(12816);
		(((v40 as u64)) as *mut i64).write_unaligned(v38);
		v42 = v32.wrapping_add(40u64);
		v43 = (!0u64);
		v44 = (fp as u64).wrapping_add(26624);
		v45 = v44.wrapping_add(0u64);
		(((v45 as u64)) as *mut u64).write_unaligned(v43);
		v47 = v44.wrapping_add(8u64);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (fp as u64).wrapping_add(18432);
		core::ptr::copy((v44 as u64) as *const u8, (v42 as u64) as *mut u8, 16);
		v52 = v32.wrapping_add(56u64);
		(((v45 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		v55 = (fp as u64).wrapping_add(18944);
		core::ptr::copy((v44 as u64) as *const u8, (v52 as u64) as *mut u8, 16);
		v58 = (fp as u64).wrapping_add(12872);
		(((v58 as u64)) as *mut u64).write_unaligned(0u64);
		v60 = (fp as u64).wrapping_add(12880);
		(((v60 as u64)) as *mut u32).write_unaligned(0u32);
		v62 = (fp as u64).wrapping_add(12884);
		v63 = ie27e0dd7a25a29ee(cx, fp.wrapping_add(26112), v2[0], v2[1], a3);
		(((v62 as u64)) as *mut u32).write_unaligned(v63);
		if ((0u32 < a3)) {
			(v67, v68, v69, v70, v71, v72) = (0u32, (9223372036854775807i64 as i64), v38, v38, 0u32, 0u64);
			'l3: loop {
				'b7: {
					v73 = v67.checked_div(128u32).unwrap_or(0);
					v74 = v73.wrapping_mul(128u32);
					v75 = v67.wrapping_add(256u32);
					v76 = (v75 < a3);
					if v76 {
						v115 = v75;
						break 'b7;
					} else {
						v115 = a3;
						break 'b7;
					}
				}
				'b11: {
					if ((v74 < v115)) {
						(v84, v85, v86, v87, v88, v89) = (v73, v68, v69, v70, v71, v72);
						'l10: loop {
							'b16: {
								v90 = (fp as u64).wrapping_add(26112);
								core::ptr::copy((v30 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
								v92 = (fp as u64).wrapping_add(26148);
								v93 = (((v92 as u64)) as *const u32).read_unaligned();
								v94 = (fp as u64).wrapping_add(26200);
								v95 = (((v94 as u64)) as *const u32).read_unaligned();
								v101 = v93.wrapping_add(a1.wrapping_mul(v95).wrapping_add(v84).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
								v103 = a3.wrapping_sub(v84.wrapping_mul(128u32));
								if ((128u32 < v103)) {
									v122 = 128u32;
									break 'b16;
								} else {
									v122 = v103;
									break 'b16;
								}
							}
							'b23: {
								v125 = (((v31.wrapping_add(((v101 as u64))) as u64)) as *const i64).read_unaligned();
								v129 = (((v31.wrapping_add(((v101.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
								v130 = (fp as u64).wrapping_add(20992);
								v134 = (((v31.wrapping_add(((v101.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v130 as u64)) as *mut u64).write_unaligned(v134);
								v136 = (fp as u64).wrapping_add(21000);
								v140 = (((v31.wrapping_add(((v101.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v136 as u64)) as *mut i64).write_unaligned(v140);
								v142 = (fp as u64).wrapping_add(21504);
								v146 = (((v31.wrapping_add(((v101.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v146);
								v148 = (fp as u64).wrapping_add(21512);
								v152 = (((v31.wrapping_add(((v101.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
								(((v148 as u64)) as *mut i64).write_unaligned(v152);
								if ((v125 < v85)) {
									v158 = v125;
									break 'b23;
								} else {
									v158 = v85;
									break 'b23;
								}
							}
							'b26: {
								(((v32 as u64)) as *mut i64).write_unaligned(v158);
								if ((v129 > v86)) {
									v164 = v129;
									break 'b26;
								} else {
									v164 = v86;
									break 'b26;
								}
							}
							'b29: {
								(((v37 as u64)) as *mut i64).write_unaligned(v164);
								if ((v125 > v87)) {
									v170 = v125;
									break 'b29;
								} else {
									v170 = v87;
									break 'b29;
								}
							}
							(((v40 as u64)) as *mut i64).write_unaligned(v170);
							v172 = (fp as u64).wrapping_add(22016);
							v173 = (fp as u64).wrapping_add(27648);
							i5a25d3183665e808(cx, fp.wrapping_add(26112), v2[0], v2[1], v42, v130, v172.wrapping_sub(v173));
							core::ptr::copy((v172 as u64) as *const u8, (v42 as u64) as *mut u8, 16);
							v177 = (fp as u64).wrapping_add(22528);
							i4c3f045725bc170c(cx, fp.wrapping_add(26112), v2[0], v2[1], v52, v142, v177.wrapping_sub(v173));
							core::ptr::copy((v177 as u64) as *const u8, (v52 as u64) as *mut u8, 16);
							v184 = (((v31.wrapping_add(((v101.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
							v186 = v88.wrapping_add(((v184 & 65535u32)));
							(((v60 as u64)) as *mut u32).write_unaligned(v186);
							v188 = (v122 as u64);
							v189 = (v129 as u64);
							v192 = (v189.wrapping_sub(((v125 as u64))).leading_zeros() as u64);
							v197 = v89.wrapping_add(v188.wrapping_mul(((64u32.wrapping_sub(((v192 as u32))) as u64))));
							(((v58 as u64)) as *mut u64).write_unaligned(v197);
							v199 = any(&v2);
							if v199 {
								v201 = v84.wrapping_add(1u32);
								if v199 {
									'b36: {
										v204 = v201.wrapping_mul(128u32);
										if v76 {
											v209 = v75;
											break 'b36;
										} else {
											v209 = a3;
											break 'b36;
										}
									}
									if ((v204 < v209)) {
										(v84, v85, v86, v87, v88, v89) = (v201, v158, v164, v170, v186, v197);
										continue 'l10;
									} else {
										(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
										break 'b11;
									}
								} else {
									(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
									break 'b11;
								}
							} else {
								(v106, v107, v108, v109, v110) = (v158, v164, v170, v186, v197);
								break 'b11;
							}
						}
					} else {
						(v106, v107, v108, v109, v110) = (v68, v69, v70, v71, v72);
						break 'b11;
					}
				}
				v111 = any(&v2);
				if v111 {
					v214 = v67.wrapping_add(2048u32);
					if v111 {
						if ((v214 < a3)) {
							(v67, v68, v69, v70, v71, v72) = (v214, v106, v107, v108, v109, v110);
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
	v78 = (fp as u64).wrapping_add(23040);
	v79 = a5.wrapping_add(v78);
	core::ptr::copy((v32 as u64) as *const u8, (v79 as u64) as *mut u8, 88);
	return ;
}

