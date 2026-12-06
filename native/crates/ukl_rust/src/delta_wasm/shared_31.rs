//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `own_live`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c957a2400b3ccbc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v14: i32;
	let mut v15: bool;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: bool;
	let mut v25: R<2>;
	let mut v30: R<4>;
	let mut v28: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v14 = 0i32;
		v15 = false;
		v16 = 0u32;
		v18 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v19 = ife3790fe9ee25741(cx, fp.wrapping_add(15360), v3, a3, a4);
		if ((!v19)) {
			v25 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if ((v18 == 4294967295u32)) {
					v30 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v28 = i5057326aec86a72b(cx, fp.wrapping_add(18944), v3, a3, a4, v18);
					v30 = v28;
					break 'b6;
				}
			}
			(v32, v33, v34, v35, v36) = (v3, splat(a1 as u32), splat(v16 as u32), splat(if v15 { u32::MAX } else { 0 }), v10);
			'l7: loop {
				'b12: {
					v37 = any(&v32);
					if v37 {
						v43 = cne_r(v33, splat(a2 as u32));
						v44 = and_r(v32, v43);
						v45 = any(&v44);
						if v45 {
							'b15: {
								v48 = fla((fp as u64).wrapping_add(9472), 80);
								v49 = fla((fp as u64).wrapping_add(12032), 80);
								i7f2369e7e182d623(cx, fp.wrapping_add(15360), v44, a0, v33);
								v51 = fla((fp as u64).wrapping_add(24064), 80);
								cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(24064), &v44, 80);
								cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12032), &v44, 80);
								v55 = ld_u32(((fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v56 = bsl_r(v44, v55, v34);
								v57 = fla((fp as u64).wrapping_add(15360), 80);
								cpyb((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(9472), &v44, 80);
								v59 = fla((fp as u64).wrapping_add(15424), 80);
								v60 = cne_r(ld_u8(((fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
								v61 = v60;
								v62 = and_r(v44, v61);
								v63 = bic_r(v44, v61);
								v64 = any(&v62);
								if v64 {
									v67 = i9ebbf4ca3a8000bc(cx, fp.wrapping_add(21504), v62, v57, splat64(a3 as u64), splat(a4 as u32));
									v69 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v67.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v72 = v69;
									break 'b15;
								} else {
									v72 = splat(v14 as u32);
									break 'b15;
								}
							}
							'b18: {
								v73 = any(&v63);
								if v73 {
									v75 = ifb0fc3ed2df0ec50(cx, fp.wrapping_add(21504), v63, v57, v30, splat(a4 as u32));
									v77 = bsl_r(v63, and_r(v75, splat(1)), v72);
									v80 = v77;
									break 'b18;
								} else {
									v80 = v72;
									break 'b18;
								}
							}
							v82 = cne_r(v80, R([vdupq_n_u32(0); 2]));
							v83 = and_r(v44, v82);
							v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v35);
							v85 = orr_r(v36, v83);
							v86 = bic_r(v44, v85);
							v87 = bsl_r(v86, v56, v33);
							(v32, v33, v34, v35, v36) = (v86, v87, v56, v84, v85);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v39 = bic_r(v3, v36);
				v40 = bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v35);
				v25 = v40;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c999d6b607d53af(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i0b7d7cc9055754ec(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ie561ebdb4bbbec62(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5c9a47e6c6b75ac0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v37: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v38: u32;
	let mut v55: R<2>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v10, 4, v19, splat(v16 as u32));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v43, v33), 4);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v55 = add_r(v33, splat(8u32 as u32));
								(v32, v33, v34) = (v43, v55, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words2(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `plan_order_order_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5cede0ddc176914c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	let mut v132: R<4>;
	let mut v134: R<4>;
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(28672), v10);
	v60 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ic2c17aa8155b9af3(cx, fp.wrapping_add(28672), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ib9bd12cf59c960a7(cx, fp.wrapping_add(28672), v10, v63);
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
					v111 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v106, v57, v110);
					v113 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v114 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v106, v57, v113);
					v116 = (((v111.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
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
				v132 = fla((fp as u64).wrapping_add(20992), 216);
				i9c748aba5827ed91(cx, fp.wrapping_add(28672), v106, splat64(v57 as u64), splat64(v74 as u64));
				v134 = fla((fp as u64).wrapping_add(44032), 216);
				cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(44032), &v106, 216);
				v137 = (((v71.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v138 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v106, v57, v137);
				v140 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v106, v57, v140);
				v143 = (((v74.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				i3fc20aca8edba537(cx, fp.wrapping_add(28672), v106, v132, splat64(v111 as u64), splat64(v114 as u64), splat64(v138 as u64), splat64(v141 as u64), v131, v143);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d02cb597d484ee9(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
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
	let mut v112: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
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
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(26880);
					i6be6210647bbee44(cx, fp.wrapping_add(56832), v105, v49, v63, v66, false);
					v112 = (fp as u64).wrapping_add(76800);
					core::ptr::copy((v112 as u64) as *const u8, (v110 as u64) as *mut u8, 216);
					core::ptr::copy((v110 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v116 = (((v110.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(33792);
					v118 = v63.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v105, v49, v119);
					v121 = (fp as u64).wrapping_add(35840);
					i758f36ddf6f7b765(cx, fp.wrapping_add(56832), v105, v120, v116);
					v123 = (fp as u64).wrapping_add(59904);
					core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
					core::ptr::copy((v121 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					v126 = (((v118 as u64)) as *const u32).read_unaligned();
					v127 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v105, v49, v126);
					v128 = (fp as u64).wrapping_add(38144);
					v130 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v105, v49, v130);
					v132 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v117 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(41472);
					if3594141d02f52bd(cx, fp.wrapping_add(56832), v105, v131, v109, v136);
					v139 = (fp as u64).wrapping_add(82944);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v142 = (fp as u64).wrapping_add(44800);
					i17585bb1c809014f(cx, fp.wrapping_add(56832), v105, v109, v117, v127, v128);
					v144 = (fp as u64).wrapping_add(89088);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 360);
					ie6b8fd021a4a4d96(cx, fp.wrapping_add(56832), v105, v142, v127, v74);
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

/// `po_rel`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d45ce56155001d1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v8: R<4>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = iba74d1607c39f43c(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = i0098dcea1dead7d9(cx, fp.wrapping_add(11776), v0, splat64(a0 as u64), v5, v6, v7);
	return v8;
}

/// `extra_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d62608699e14b66(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d7ef773789b6efb(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i8a5a300a4cb60d64(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d9115c3c7a9f4f4(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i4c7fd35539ff7c0a(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5d912b3b5a161b22(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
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

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5db2f2716ec9662d(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ia68db0f599d26f31(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5dc0c9f91439b121(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5de5acd90d160d21(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `k0_nodes`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e3d2e655c609172(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = if4efe24dd03617c6(cx, fp.wrapping_add(6656), v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5e6f0f51d27a7344(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = iabeeb9750079e0a2(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = iabeeb9750079e0a2(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5ea69cd993a3f4f5(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v29: R<2>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v126: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v131: R<2>;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v172: u32;
	let mut v196: R<2>;
	let mut v217: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v193: bool;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v205: bool;
	let mut v206: R<2>;
	let mut v209: u32;
	let mut v236: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v262: u32;
	let mut v249: u32;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: bool;
	let mut v254: u32;
	let mut v281: u32;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v349: u32;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v351: u32;
	let mut v354: u64;
	let mut v355: u32;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v291: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v371: u32;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v399: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v302: u64;
	let mut v303: u32;
	let mut v381: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v439: bool;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v308: u32;
	let mut v309: bool;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v441: bool;
	let mut v573: R<2>;
	let mut v574: u32;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v314: u32;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v553: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v601: u32;
	let mut v975: u64;
	let mut v976: R<2>;
	let mut v1003: u64;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v637: R<2>;
	let mut v638: R<4>;
	let mut v639: R<2>;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v655: bool;
	let mut v324: bool;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v458: u32;
	let mut v459: u32;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v657: bool;
	let mut v1022: u64;
	let mut v1024: u32;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v967: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v481: bool;
	let mut v660: R<2>;
	let mut v661: u32;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v672: u32;
	let mut v677: u32;
	let mut v681: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v341: u32;
	let mut v545: u32;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v500: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v708: bool;
	let mut v524: u32;
	let mut v528: u32;
	let mut v529: bool;
	let mut v532: R<2>;
	let mut v505: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v712: u64;
	let mut v713: u32;
	let mut v716: R<2>;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v542: R<2>;
	let mut v539: bool;
	let mut v540: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v510: R<2>;
	let mut v959: u32;
	let mut v719: bool;
	let mut v543: R<2>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v747: bool;
	let mut v721: R<2>;
	let mut v751: R<2>;
	let mut v754: R<2>;
	let mut v722: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v736: u64;
	let mut v737: u32;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: u32;
	let mut v742: R<2>;
	let mut v743: u32;
	let mut v745: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v808: bool;
	let mut v767: u32;
	let mut v774: R<2>;
	let mut v893: R<2>;
	let mut v813: u32;
	let mut v814: u32;
	let mut v815: bool;
	let mut v818: R<2>;
	let mut v771: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v881: R<2>;
	let mut v882: u32;
	let mut v894: bool;
	let mut v828: R<2>;
	let mut v825: bool;
	let mut v826: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: bool;
	let mut v778: u32;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v891: R<2>;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v840: R<2>;
	let mut v901: u32;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v841: bool;
	let mut v917: bool;
	let mut v920: R<2>;
	let mut v925: u32;
	let mut v929: u32;
	let mut v931: u32;
	let mut v935: u32;
	let mut v936: bool;
	let mut v939: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v946: R<2>;
	let mut v944: R<2>;
	let mut v940: R<2>;
	let mut v951: R<2>;
	let mut v953: R<4>;
	let mut v954: R<2>;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v949: R<2>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v874: R<2>;
	let mut v876: R<2>;
	v29 = k;
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(46080), v29);
	v94 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = ic2c17aa8155b9af3(cx, fp.wrapping_add(46080), v29, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v101 = ib9bd12cf59c960a7(cx, fp.wrapping_add(46080), v29, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v117 = v116.wrapping_add(360u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = (v118 != 0u32);
			if v119 {
				v126 = v119;
				break 'b5;
			} else {
				v123 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v124 = (v123 != 0u32);
				v126 = v124;
				break 'b5;
			}
		}
		if v126 {
			return ;
		} else {
			v131 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
			v136 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v138 = cge_r(v131, splat(v136 as u32));
			v139 = and_r(v29, v138);
			v140 = bic_r(v29, v139);
			v141 = any(&v140);
			if v141 {
				'b14: {
					v143 = (fp as u64).wrapping_add(26880);
					i102fc6711a2d6a7c(cx, fp.wrapping_add(46080), v140, v91, v108);
					v145 = (fp as u64).wrapping_add(60928);
					core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 216);
					v148 = (((v143.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v151 = if4efe24dd03617c6(cx, fp.wrapping_add(46080), v140, v91, v150);
					v152 = i97ff22b2ae30e519(cx, fp.wrapping_add(46080), v140, v91, v108);
					v154 = (((v151.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v155 = v151.wrapping_add(536u64);
					v156 = (((v155 as u64)) as *const u32).read_unaligned();
					if v141 {
						if ((0u32 < v152)) {
							v159 = 0u32;
							'l15: loop {
								'b25: {
									v161 = 2560u32.wrapping_add(24u32.wrapping_mul(v159));
									v164 = (((v151.wrapping_add(((v161 as u64))) as u64)) as *const u32).read_unaligned();
									v168 = (((v151.wrapping_add(((v161.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = (((v151.wrapping_add(((v161.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v172 == 0u32)) {
										if ((v168 > 0u32)) {
											v188 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v164)) as u64))) as u64)) as *const u32).read_unaligned();
											v192 = (((v151.wrapping_add(((v188.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v193 = (v192 != 0u32);
											if v193 {
												v205 = i1b29bb8c80bf4452(cx, fp.wrapping_add(46080), v140, v151, v188);
												v206 = bsl_r(v140, splat(if v205 { u32::MAX } else { 0 }), splat(if v193 { u32::MAX } else { 0 }));
												v196 = v206;
												break 'b25;
											} else {
												v196 = splat(if v193 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v196 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v196 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v199 = v151.wrapping_add(((v161.wrapping_add(8u32) as u64)));
								v200 = v196;
								v201 = bic_r(v140, v200);
								(((v199 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32)))[last(&v140)] as u32));
								if v141 {
									v209 = v159.wrapping_add(1u32);
									if v141 {
										if ((v209 < v152)) {
											v159 = v209;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					if v141 {
						if ((0u32 < v152)) {
							v217 = 0u32;
							'l26: loop {
								'b42: {
									v219 = 2560u32.wrapping_add(24u32.wrapping_mul(v217));
									v222 = v151.wrapping_add(((v219.wrapping_add(8u32) as u64)));
									v223 = (((v222 as u64)) as *const u32).read_unaligned();
									if ((((v223 & 1u32)) != 0u32)) {
										v236 = (((v151.wrapping_add(((v219 as u64))) as u64)) as *const u32).read_unaligned();
										v241 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v236)) as u64))) as u64)) as *const u32).read_unaligned();
										v245 = (((v151.wrapping_add(((v241.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v246 = i0aedd1bc37e30457(cx, fp.wrapping_add(48128), v140, v151, v152, v154, v245, v245);
										if v246 {
											v249 = (((v222 as u64)) as *const u32).read_unaligned();
											(((v222 as u64)) as *mut u32).write_unaligned(((v249 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v141 {
									v254 = v217.wrapping_add(1u32);
									if v141 {
										if ((v254 < v152)) {
											v217 = v254;
											continue 'l26;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v141 {
						if ((0u32 < v152)) {
							v262 = 0u32;
							'l43: loop {
								'b57: {
									v264 = 2560u32.wrapping_add(24u32.wrapping_mul(v262));
									v267 = v151.wrapping_add(((v264.wrapping_add(12u32) as u64)));
									v268 = (((v267 as u64)) as *const u32).read_unaligned();
									v269 = (v268 == 0u32);
									if v269 {
										v281 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v283 = bsl_r(v140, splat(if ((v281 > 0u32)) { u32::MAX } else { 0 }), splat(if v269 { u32::MAX } else { 0 }));
										v286 = v283;
										break 'b57;
									} else {
										v286 = splat(if v269 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v287 = v286;
									v288 = and_r(v140, v287);
									v289 = any(&v288);
									if v289 {
										v291 = i56c06231f8774461(cx, fp.wrapping_add(46080), v288, v151, v152, v154, v262);
										v292 = bsl_r(v288, splat(if v291 { u32::MAX } else { 0 }), v286);
										v295 = v292;
										break 'b70;
									} else {
										v295 = v286;
										break 'b70;
									}
								}
								'b85: {
									v296 = v295;
									v297 = and_r(v140, v296);
									v298 = any(&v297);
									if v298 {
										v302 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v303 = (((v302 as u64)) as *const u32).read_unaligned();
										(((v302 as u64)) as *mut u32).write_unaligned(((v303 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v308 = (((v267 as u64)) as *const u32).read_unaligned();
									v309 = (v308 == 0u32);
									if v309 {
										v314 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v316 = bsl_r(v140, splat(if ((v314 > 0u32)) { u32::MAX } else { 0 }), splat(if v309 { u32::MAX } else { 0 }));
										v319 = v316;
										break 'b105;
									} else {
										v319 = splat(if v309 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v320 = v319;
									v321 = and_r(v140, v320);
									v322 = any(&v321);
									if v322 {
										v324 = ia22e48046fde28c1(cx, fp.wrapping_add(46080), v321, v151, v152, v154, v262);
										v325 = bsl_r(v321, splat(if v324 { u32::MAX } else { 0 }), v319);
										v328 = v325;
										break 'b123;
									} else {
										v328 = v319;
										break 'b123;
									}
								}
								'b141: {
									v329 = v328;
									v330 = and_r(v140, v329);
									v331 = any(&v330);
									if v331 {
										v335 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v336 = (((v335 as u64)) as *const u32).read_unaligned();
										(((v335 as u64)) as *mut u32).write_unaligned(((v336 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v141 {
									v341 = v262.wrapping_add(1u32);
									if v141 {
										if ((v341 < v152)) {
											v262 = v341;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v141 {
						if ((0u32 < v152)) {
							v349 = 0u32;
							'l58: loop {
								'b71: {
									v351 = 2560u32.wrapping_add(24u32.wrapping_mul(v349));
									v354 = v151.wrapping_add(((v351.wrapping_add(8u32) as u64)));
									v355 = (((v354 as u64)) as *const u32).read_unaligned();
									if ((((v355 & 8u32)) != 0u32)) {
										(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v371 = (((v354 as u64)) as *const u32).read_unaligned();
										if ((((v371 & 16u32)) != 0u32)) {
											(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(13u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v141 {
									v381 = v349.wrapping_add(1u32);
									if v141 {
										if ((v381 < v152)) {
											v349 = v381;
											continue 'l58;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v141 {
						if ((0u32 < v152)) {
							(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v140, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v399 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v402 = (((base_on(&v389, (v151.wrapping_add(((v399 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v406 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v410 != 0u32)) {
										(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
										break 'b88;
									} else {
										v439 = any(&v389);
										if v439 {
											v441 = id2547a0caa978baa(cx, fp.wrapping_add(46080), v389, v151, v152, v154, v390);
											if v439 {
												if ((0u32 < v406)) {
													(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v389, 0u32, v391, v392, v393, v394, v395, v396, v397);
													'l118: loop {
														'b142: {
															'b136: {
																v458 = (((base_on(&v444, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v402.wrapping_add(v445))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v459 = i3d20451953db1bac(cx, fp.wrapping_add(46080), v444, v151, v458);
																if v441 {
																	if ((v459 == 3u32)) {
																		(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v481 = any(&v444);
															if v481 {
																'b160: {
																	if ((v459 == 0u32)) {
																		v487 = bsl_r(v444, add_r(v446, splat(1u32 as u32)), v446);
																		(v491, v492, v493, v494, v495, v496) = (v487, v447, v448, v449, v450, v451);
																		break 'b160;
																	} else {
																		if ((v459 == 1u32)) {
																			v500 = bsl_r(v444, add_r(v447, splat(1u32 as u32)), v447);
																			(v491, v492, v493, v494, v495, v496) = (v446, v500, v448, v449, v450, v451);
																			break 'b160;
																		} else {
																			if ((v459 == 2u32)) {
																				v505 = bsl_r(v444, add_r(v448, splat(1u32 as u32)), v448);
																				(v491, v492, v493, v494, v495, v496) = (v446, v447, v505, v449, v450, v451);
																				break 'b160;
																			} else {
																				if ((v459 == 3u32)) {
																					v510 = bsl_r(v444, add_r(v449, splat(1u32 as u32)), v449);
																					(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v510, v450, v451);
																					break 'b160;
																				} else {
																					if ((v459 == 4u32)) {
																						v515 = bsl_r(v444, add_r(v450, splat(1u32 as u32)), v450);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v515, v451);
																						break 'b160;
																					} else {
																						v518 = bsl_r(v444, add_r(v451, splat(1u32 as u32)), v451);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v450, v518);
																						break 'b160;
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v497 = (v459 == 2u32);
																	if v497 {
																		'b185: {
																			v524 = (((v151.wrapping_add(((v458.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v528 = (((v151.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v529 = (v524 == v528);
																			if v529 {
																				v542 = splat(if v529 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v539 = i0aedd1bc37e30457(cx, fp.wrapping_add(48128), v444, v151, v152, v154, v524, v528);
																				v540 = bsl_r(v444, splat(if v539 { u32::MAX } else { 0 }), splat(if v529 { u32::MAX } else { 0 }));
																				v542 = v540;
																				break 'b185;
																			}
																		}
																		v543 = bsl_r(v444, v542, splat(if v497 { u32::MAX } else { 0 }));
																		v532 = v543;
																		break 'b179;
																	} else {
																		v532 = splat(if v497 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v533 = v532;
																v534 = and_r(v444, v533);
																v536 = bsl_r(v534, add_r(v452, splat(1u32 as u32)), v452);
																(v466, v467, v468, v469, v470, v471, v472) = (v491, v492, v493, v494, v495, v496, v536);
																break 'b142;
															} else {
																(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																break 'b142;
															}
														}
														v473 = bic_r(v444, v139);
														v474 = any(&v473);
														if v474 {
															v545 = v445.wrapping_add(1u32);
															if v474 {
																if ((v545 < v406)) {
																	(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v473, v545, v466, v467, v468, v469, v470, v471, v472);
																	continue 'l118;
																} else {
																	(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																	break 'b88;
																}
															} else {
																(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																break 'b88;
															}
														} else {
															(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
															break 'b88;
														}
													}
												} else {
													(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
													break 'b88;
												}
											} else {
												(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
												break 'b88;
											}
										} else {
											(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
											break 'b88;
										}
									}
								}
								v435 = bic_r(v389, v139);
								v436 = any(&v435);
								if v436 {
									v553 = v390.wrapping_add(1u32);
									if v436 {
										if ((v553 < v152)) {
											(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v435, v553, v428, v429, v430, v431, v432, v433, v434);
											continue 'l74;
										} else {
											(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
											break 'b69;
										}
									} else {
										(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
										break 'b69;
									}
								} else {
									(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
									break 'b69;
								}
							}
						} else {
							(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v420 = bic_r(v140, v139);
				v421 = any(&v420);
				if v421 {
					'b93: {
						v562 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v413));
						v564 = add_r(v562, mul_r(splat(4u32 as u32), v414));
						v566 = add_r(v564, mul_r(splat(4u32 as u32), v415));
						v568 = add_r(v566, mul_r(splat(4u32 as u32), v416));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v417));
						if v421 {
							if ((0u32 < v152)) {
								(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v420, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v418, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v590 = 2560u32.wrapping_add(24u32.wrapping_mul(v574));
										v593 = (((base_on(&v573, (v151.wrapping_add(((v590 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v597 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v601 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v601 != 0u32)) {
											v637 = bsl_r(v573, add_r(v575, splat(1u32 as u32)), v575);
											v638 = i901a19da726b1650(cx, fp.wrapping_add(46080), v573, v91, v148, v574, 0u32);
											v639 = lo::<2, 4>(v638);
											v640 = i901a19da726b1650(cx, fp.wrapping_add(46080), v573, v91, v148, v574, 1u32);
											v641 = lo::<2, 4>(v640);
											v642 = ceq_r(v576, splat(0u32 as u32));
											v644 = orr_r(v642, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(v577.0[r])))));
											v645 = ceq_r(v639, v577);
											v649 = orr_r(v644, and_r(v645, clt_r(v641, v578)));
											v650 = and_r(v573, v649);
											v651 = bsl_r(v650, v639, v577);
											v652 = bsl_r(v650, v641, v578);
											v653 = bsl_r(v650, splat(v601 as u32), v576);
											(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v637, v653, v651, v652, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
											break 'b119;
										} else {
											v655 = any(&v573);
											if v655 {
												v657 = id2547a0caa978baa(cx, fp.wrapping_add(46080), v573, v151, v152, v154, v574);
												if v655 {
													if ((0u32 < v597)) {
														(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v573, 0u32, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														'l147: loop {
															'b174: {
																'b165: {
																	v672 = v593.wrapping_add(v661);
																	v677 = (((base_on(&v660, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v672)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v681 = (((base_on(&v660, (v151.wrapping_add(((v677.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v682 = v677.wrapping_add(48u32);
																	v683 = i3d20451953db1bac(cx, fp.wrapping_add(46080), v660, v151, v677);
																	if v657 {
																		if ((v683 == 3u32)) {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v708 = any(&v660);
																if v708 {
																	v712 = v151.wrapping_add(((v677.wrapping_add(8u32) as u64)));
																	v713 = (((v712 as u64)) as *const u32).read_unaligned();
																	(v716, v717, v718) = (v660, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b196: {
																			v719 = any(&v716);
																			if v719 {
																				'b197: {
																					v747 = (v717 < 8u32);
																					if v747 {
																						v751 = bsl_r(v716, ceq_r(v718, splat(4294967295u32 as u32)), splat(if v747 { u32::MAX } else { 0 }));
																						v754 = v751;
																						break 'b197;
																					} else {
																						v754 = splat(if v747 { u32::MAX } else { 0 });
																						break 'b197;
																					}
																				}
																				v755 = v754;
																				v756 = and_r(v716, v755);
																				v757 = any(&v756);
																				if v757 {
																					'b213: {
																						if ((v713 != 0u32)) {
																							v767 = (((v151.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v717))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v767 == v713)) {
																								v771 = bsl_r(v756, splat(v717 as u32), v718);
																								v774 = v771;
																								break 'b213;
																							} else {
																								v774 = v718;
																								break 'b213;
																							}
																						} else {
																							v774 = v718;
																							break 'b213;
																						}
																					}
																					v775 = bic_r(v756, v139);
																					v776 = any(&v775);
																					if v776 {
																						v778 = v717.wrapping_add(1u32);
																						(v716, v717, v718) = (v775, v778, v774);
																						continue 'l184;
																					} else {
																						v721 = v774;
																						break 'b196;
																					}
																				} else {
																					v721 = v718;
																					break 'b196;
																				}
																			} else {
																				v721 = v718;
																				break 'b196;
																			}
																		}
																		'b202: {
																			v722 = bic_r(v660, v139);
																			if any(&v722) { (((v151.wrapping_add(((v677.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v721)[last(&v722)] as u32)); }
																			v727 = ceq_r(v721, splat(4294967295u32 as u32));
																			v728 = (v683 == 0u32);
																			v730 = and_r(v727, splat(if v728 { u32::MAX } else { 0 }));
																			v731 = and_r(v722, v730);
																			v733 = bsl_r(v731, add_r(v662, splat(1u32 as u32)), v662);
																			v736 = v151.wrapping_add(((v677.wrapping_add(28u32) as u64)));
																			v737 = (((base_on(&v722, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v739 = cgt_r(splat(v737 as u32), v663);
																			v740 = and_r(v722, v739);
																			v741 = (((base_on(&v740, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v742 = bsl_r(v740, splat(v741 as u32), v663);
																			v743 = i59ea1f512f47d581(cx, fp.wrapping_add(46080), v722, v151, v677);
																			v745 = bsl_r(v722, add_r(v664, splat(v743 as u32)), v664);
																			if v728 {
																				v782 = bsl_r(v722, add_r(v665, splat(1u32 as u32)), v665);
																				v784 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v665));
																				{ let i = words2(v784); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v791, v792, v793, v794, v795, v796, v797) = (v782, v666, v667, v668, v669, v670, v671);
																				break 'b202;
																			} else {
																				if ((v683 == 1u32)) {
																					v801 = bsl_r(v722, add_r(v666, splat(1u32 as u32)), v666);
																					v803 = add_r(v562, mul_r(splat(4u32 as u32), v666));
																					{ let i = words2(v803); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v791, v792, v793, v794, v795, v796, v797) = (v665, v801, v667, v668, v669, v670, v671);
																					break 'b202;
																				} else {
																					'b219: {
																						v808 = (v683 == 2u32);
																						if v808 {
																							'b225: {
																								v813 = (((base_on(&v722, (v151.wrapping_add(((v682.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v814 = (((base_on(&v722, (v712 as u64)) as u64)) as *const u32).read_unaligned();
																								v815 = (v813 == v814);
																								if v815 {
																									v828 = splat(if v815 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v825 = i0aedd1bc37e30457(cx, fp.wrapping_add(48128), v722, v151, v152, v154, v813, v814);
																									v826 = bsl_r(v722, splat(if v825 { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																									v828 = v826;
																									break 'b225;
																								}
																							}
																							v829 = bsl_r(v722, v828, splat(if v808 { u32::MAX } else { 0 }));
																							v818 = v829;
																							break 'b219;
																						} else {
																							v818 = splat(if v808 { u32::MAX } else { 0 });
																							break 'b219;
																						}
																					}
																					'b231: {
																						v819 = v818;
																						v820 = and_r(v722, v819);
																						v821 = bic_r(v722, v819);
																						v822 = any(&v820);
																						if v822 {
																							v832 = bsl_r(v820, add_r(v667, splat(1u32 as u32)), v667);
																							v834 = add_r(v564, mul_r(splat(4u32 as u32), v667));
																							{ let i = words2(v834); stj_u32(v820, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v840 = v832;
																							break 'b231;
																						} else {
																							v840 = v667;
																							break 'b231;
																						}
																					}
																					v841 = any(&v821);
																					if v841 {
																						if v808 {
																							v846 = bsl_r(v821, add_r(v668, splat(1u32 as u32)), v668);
																							v848 = add_r(v564, mul_r(splat(4u32 as u32), v668));
																							{ let i = words2(v848); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v846, v669, v670, v671);
																							break 'b202;
																						} else {
																							if ((v683 == 3u32)) {
																								v856 = bsl_r(v821, add_r(v669, splat(1u32 as u32)), v669);
																								v858 = add_r(v566, mul_r(splat(4u32 as u32), v669));
																								{ let i = words2(v858); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v856, v670, v671);
																								break 'b202;
																							} else {
																								if ((v683 == 4u32)) {
																									v866 = bsl_r(v821, add_r(v670, splat(1u32 as u32)), v670);
																									v868 = add_r(v568, mul_r(splat(4u32 as u32), v670));
																									{ let i = words2(v868); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v866, v671);
																									break 'b202;
																								} else {
																									v874 = bsl_r(v821, add_r(v671, splat(1u32 as u32)), v671);
																									v876 = add_r(v570, mul_r(splat(4u32 as u32), v671));
																									{ let i = words2(v876); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v874);
																									break 'b202;
																								}
																							}
																						}
																					} else {
																						(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v671);
																						break 'b202;
																					}
																				}
																			}
																		}
																		'b216: {
																			v798 = any(&v722);
																			if v798 {
																				if ((0u32 < v681)) {
																					(v881, v882) = (splat(v682 as u32), 0u32);
																					'l222: loop {
																						v883 = add_r(v881, splat(8u32 as u32));
																						v886 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v722, v883), 1);
																						v891 = bsl_r(v722, add_r(v881, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v886)))), v881);
																						if v798 {
																							v901 = v882.wrapping_add(1u32);
																							if v798 {
																								if ((v901 < v681)) {
																									(v881, v882) = (v891, v901);
																									continue 'l222;
																								} else {
																									v893 = v891;
																									break 'b216;
																								}
																							} else {
																								v893 = v891;
																								break 'b216;
																							}
																						} else {
																							v893 = v891;
																							break 'b216;
																						}
																					}
																				} else {
																					v893 = splat(v682 as u32);
																					break 'b216;
																				}
																			} else {
																				v893 = splat(v682 as u32);
																				break 'b216;
																			}
																		}
																		'b230: {
																			v894 = (v683 < 4u32);
																			if v894 {
																				v909 = bsl_r(v722, splat(if v657 { u32::MAX } else { 0 }), splat(if v894 { u32::MAX } else { 0 }));
																				v912 = v909;
																				break 'b230;
																			} else {
																				v912 = splat(if v894 { u32::MAX } else { 0 });
																				break 'b230;
																			}
																		}
																		'b242: {
																			v913 = v912;
																			v914 = bic_r(v722, v913);
																			v915 = any(&v914);
																			if v915 {
																				'b247: {
																					v917 = (v683 >= 4u32);
																					if v917 {
																						'b252: {
																							v925 = i3372a4012750dbad(cx, fp.wrapping_add(47616), v914, v151, v677);
																							v929 = (((v151.wrapping_add(((v925.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v931 = ((v929 & 234881024u32)).wrapping_shr(25u32 as u32);
																							v935 = (((v151.wrapping_add(((v677.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v936 = (v935 == 3u32);
																							if v936 {
																								v946 = splat(if v936 { u32::MAX } else { 0 });
																								break 'b252;
																							} else {
																								v944 = bsl_r(v914, splat(if ((v931 == 3u32)) { u32::MAX } else { 0 }), splat(if v936 { u32::MAX } else { 0 }));
																								v946 = v944;
																								break 'b252;
																							}
																						}
																						v949 = bsl_r(v914, orr_r(v946, splat(if ((v931 == 4u32)) { u32::MAX } else { 0 })), splat(if v917 { u32::MAX } else { 0 }));
																						v939 = v949;
																						break 'b247;
																					} else {
																						v939 = splat(if v917 { u32::MAX } else { 0 });
																						break 'b247;
																					}
																				}
																				v940 = bsl_r(v914, v939, v912);
																				v920 = v940;
																				break 'b242;
																			} else {
																				v920 = v912;
																				break 'b242;
																			}
																		}
																		v921 = v920;
																		v922 = and_r(v722, v921);
																		v923 = any(&v922);
																		if v923 {
																			v951 = add_r(v893, splat(12u32 as u32));
																			v953 = add64(splat64(v151 as u64), cat_w(v951, R([vdupq_n_u32(0); 2])));
																			v954 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v922, v951), 1);
																			{ let i = words2(v951); stj_u32(v922, orr_r(v954, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		} else {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		}
																	}
																} else {
																	(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																	break 'b174;
																}
															}
															v700 = bic_r(v660, v139);
															v701 = any(&v700);
															if v701 {
																v959 = v661.wrapping_add(1u32);
																if v701 {
																	if ((v959 < v597)) {
																		(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v700, v959, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		continue 'l147;
																	} else {
																		(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		break 'b119;
																	}
																} else {
																	(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																	break 'b119;
																}
															} else {
																(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																break 'b119;
															}
														}
													} else {
														(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														break 'b119;
													}
												} else {
													(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
													break 'b119;
												}
											} else {
												(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
												break 'b119;
											}
										}
									}
									v633 = bic_r(v573, v139);
									v634 = any(&v633);
									if v634 {
										v967 = v574.wrapping_add(1u32);
										if v634 {
											if ((v967 < v152)) {
												(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v633, v967, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
												continue 'l102;
											} else {
												(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
												break 'b93;
											}
										} else {
											(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
											break 'b93;
										}
									} else {
										(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
										break 'b93;
									}
								}
							} else {
								(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v611 = bic_r(v420, v139);
					v612 = any(&v611);
					if v612 {
						'b122: {
							v975 = v151.wrapping_add(508u64);
							v976 = i347664d53cfc006a(cx, fp.wrapping_add(46080), v611, v151, v152);
							(((v975 as u64)) as *mut u32).write_unaligned((words2(v976)[last(&v611)] as u32));
							(((v151.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v604)[last(&v611)] as u32));
							(((v151.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v605)[last(&v611)] as u32));
							(((v151.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v413)[last(&v611)] as u32));
							(((v155 as u64)) as *mut u32).write_unaligned(v156);
							(((v151.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v414)[last(&v611)] as u32));
							(((v151.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v562)[last(&v611)] as u32));
							(((v151.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v611)] as u32));
							(((v151.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v564)[last(&v611)] as u32));
							(((v151.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v416)[last(&v611)] as u32));
							(((v151.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v566)[last(&v611)] as u32));
							(((v151.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v606)[last(&v611)] as u32));
							(((v151.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v611)] as u32));
							(((v151.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v607)[last(&v611)] as u32));
							v1003 = v151.wrapping_add(576u64);
							(((v1003 as u64)) as *mut u32).write_unaligned((words2(add_r(v417, v419))[last(&v611)] as u32));
							(((v151.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v568)[last(&v611)] as u32));
							v1009 = cne_r(v608, splat(0u32 as u32));
							v1010 = and_r(v611, v1009);
							v1011 = any(&v1010);
							if v1011 {
								(((v151.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v608)[last(&v1010)] as u32));
								(((v151.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v609)[last(&v1010)] as i32));
								(((v151.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v610)[last(&v1010)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1022 = v116.wrapping_add(412u64);
						v1024 = (((v151.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1022 as u64)) as *mut u32).write_unaligned(v1024.wrapping_sub(320u32));
						v1028 = cne_r(v604, splat(0u32 as u32));
						v1029 = and_r(v611, v1028);
						v1030 = any(&v1029);
						if v1030 {
							(((v117 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v608))[last(&v1029)] as u32));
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

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5eb932f3acbcf609(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i0568499b76b750e6(cx, fp.wrapping_add(2560), v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = if4fb50f6951425a0(cx, fp.wrapping_add(2560), v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i0568499b76b750e6(cx, fp.wrapping_add(2560), v35, a0, splat(0u32 as u32));
				v39 = if4fb50f6951425a0(cx, fp.wrapping_add(2560), v35, v38, a1);
				v41 = ia1bc33b1419068fc(cx, fp.wrapping_add(2560), v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = ia1bc33b1419068fc(cx, fp.wrapping_add(2560), v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 2]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<2, 4>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<2, 4>(cat_w(v43, R([vdupq_n_u32(0); 2]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = i50f5f394b2086183(cx, fp.wrapping_add(0), v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `po_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i5efae557aecec96e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	v0 = k;
	v5 = lda_u64(a1, v0);
	v6 = add64(a1, splat64(72u64 as u64));
	v7 = lda_u64(a1, v0);
	v8 = i0e636de471a0619c(cx, fp.wrapping_add(11776), v0, a0, v7, v6, a2);
	v9 = i61a85e0e95d12466(cx, fp.wrapping_add(11776), v0, a0, v5, v6, v8);
	return v9;
}

