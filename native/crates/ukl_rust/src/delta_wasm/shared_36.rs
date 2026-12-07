//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i649bb6a043170dc2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v30: R<2>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 384);
			v20 = (fp as u64).wrapping_add(21248);
			v21 = (fp as u64).wrapping_add(66560);
			i44ef48a16738d6f2(cx, fp.wrapping_add(34816), v1, a0, v15, 0u32, a1, 1u32, a2, v20.wrapping_sub(v21));
			v24 = fla((fp as u64).wrapping_add(21248), 384);
			v25 = (l64(v24)[first(&v1) & 7] as u64);
			core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 384), [(v20 as u64); 8], &v1, 384);
			v28 = ib12153af08d061e4(cx, fp.wrapping_add(34816), v1, v19);
			(v32, v33, v34, v35, v36) = (v1, v28, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v37 = any(&v32);
				if v37 {
					v40 = cne_r(v33, splat(4294967295u32 as u32));
					v41 = and_r(v32, v40);
					v42 = any(&v41);
					if v42 {
						'b11: {
							v45 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(34816), v41, a0, splat(v15 as u32), v33, splat(2u32 as u32));
							v46 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(34816), v41, a0, splat(v15 as u32), v33, splat(3u32 as u32));
							v47 = (!a3);
							if v47 {
								v50 = lt64s(splat64(a4 as u64), v45);
								v51 = eq64(splat64(a4 as u64), v45);
								v56 = bsl_r(v41, ceq_r(orr_r(v50, and_r(v51, lt64s(splat64(a5 as u64), v46))), R([vdupq_n_u32(0); 2])), splat(if v47 { u32::MAX } else { 0 }));
								v59 = v56;
								break 'b11;
							} else {
								v59 = splat(if v47 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v60 = v59;
							v61 = and_r(v41, v60);
							v62 = bic_r(v41, v61);
							v63 = any(&v62);
							if v63 {
								'b17: {
									v65 = ceq_r(v34, splat(4294967295u32 as u32));
									v66 = v65;
									v67 = bic_r(v62, v66);
									v68 = any(&v67);
									if v68 {
										v75 = lt64s(v45, v35);
										v76 = eq64(v45, v35);
										v80 = bsl_r(v67, orr_r(v75, and_r(v76, lt64s(v46, v36))), v65);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v65;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v62, v84);
								v86 = bsl_r(v85, v33, v34);
								v87 = bsl_w(v85, v45, v35);
								v88 = bsl_w(v85, v46, v36);
								(v71, v72, v73) = (v86, v87, v88);
								break 'b16;
							} else {
								(v71, v72, v73) = (v34, v35, v36);
								break 'b16;
							}
						}
						if v42 {
							v90 = ib12153af08d061e4(cx, fp.wrapping_add(34816), v41, v19);
							(v32, v33, v34, v35, v36) = (v41, v90, v71, v72, v73);
							continue 'l4;
						} else {
							v30 = v71;
							break 'b3;
						}
					} else {
						v30 = v34;
						break 'b3;
					}
				} else {
					v30 = v34;
					break 'b3;
				}
			}
		}
	}
	return v30;
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i64a9ef076e5291b8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v32: bool;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: u32;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v13 = (l64(a0)[first(&v0) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			(v24, v25, v26, v27, v28, v29, v30, v31) = (v0, a1, 0u32, splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), splat(v11 as u32), v4);
			'l3: loop {
				'b9: {
					v32 = any(&v24);
					if v32 {
						v39 = cne_r(v25, splat(4294967295u32 as u32));
						v42 = and_r(v39, splat(if ((v26 < 65u32)) { u32::MAX } else { 0 }));
						v43 = and_r(v24, v42);
						v44 = any(&v43);
						if v44 {
							'b12: {
								v47 = fla((fp as u64).wrapping_add(9216), 80);
								v48 = (l64(a0)[first(&v43) & 7] as u64);
								v50 = eq64(a0, splat64(v48 as u64));
								v51 = bic_r(v43, v50);
								v52 = any(&v51);
								if v52 {
									v55 = (fp as u64).wrapping_add(9216);
									v56 = (fp as u64).wrapping_add(20992);
									i7cfd740552a3f27f(cx, fp.wrapping_add(12288), v43, a0, v25, v55.wrapping_sub(v56));
									break 'b12;
								} else {
									v60 = (fp as u64).wrapping_add(9216);
									v61 = (fp as u64).wrapping_add(20992);
									i24fd5690fc2e3f96(cx, fp.wrapping_add(12288), v43, v48, v25, v60.wrapping_sub(v61));
									break 'b12;
								}
							}
							v66 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(44u64)) as *const u8, iota(0), 80);
							v68 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v70 = ld_u32(((fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v71 = bsl_r(v43, v66, v27);
							v72 = bsl_r(v43, v68, v28);
							v73 = bsl_r(v43, v70, v29);
							v75 = cge_r(a2, v71);
							v76 = and_r(v43, v75);
							v78 = clt_r(a2, v72);
							v79 = bic_r(v76, v78);
							v81 = bsl_r(v76, bsl_r(v79, splat(4294967295u32 as u32), v25), v30);
							v82 = orr_r(v31, v76);
							v83 = bic_r(v43, v82);
							v84 = bsl_r(v83, v73, v25);
							v85 = any(&v83);
							if v85 {
								v87 = v26.wrapping_add(1u32);
								(v24, v25, v26, v27, v28, v29, v30, v31) = (v83, v84, v87, v71, v72, v73, v81, v82);
								continue 'l3;
							} else {
								(v34, v35) = (v82, v81);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v0, v34);
				v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
				v22 = v37;
				break 'b4;
			}
		} else {
			v20 = i230a918242407fa2(cx, fp.wrapping_add(0), v0, v13, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `wave_gate_lowest_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i64ac44e201f6d9e7(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u32;
	let mut v73: bool;
	let mut v80: bool;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: u64;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	v5 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7936);
	v48 = (fp as u64).wrapping_add(37888);
	ifda0216f638d56dc(cx, fp.wrapping_add(20992), v5, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7936), 176);
	v52 = (l64(v51)[first(&v5) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v72 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v73 = (v72 != 0u32);
			if v73 {
				v80 = v73;
				break 'b5;
			} else {
				v77 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 0u32);
				v80 = v78;
				break 'b5;
			}
		}
		if v80 {
			return ;
		} else {
			v85 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v90 = (((v69.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v85, splat(v90 as u32));
			v93 = and_r(v5, v92);
			v94 = bic_r(v5, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v99 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v94, v47, v98);
				v100 = mul_r(splat(8u32 as u32), v85);
				v103 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v100, splat(5u32 as u32))));
				v106 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v94, v103), 1);
				v108 = ceq_r(v106, splat(1u32 as u32));
				v109 = and_r(v94, v108);
				v110 = any(&v109);
				if v110 {
					v113 = v99.wrapping_add(372u64);
					v116 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v100, splat(4u32 as u32))));
					v119 = ldg_u32_o((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v109, v116), 1);
					{ let b = bits(&v109); let xs = words2(sub_r(splat(4294967295u32 as u32), v119)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v113 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `enc_cost`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i64e7adf599bf1d7a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `layer_kept`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i650f87e5aa1380fa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u64, a3: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v70: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	'b5: {
		v5 = k;
		v82 = fla((fp as u64).wrapping_add(0), 4);
		v83 = (fp as u64).wrapping_add(0);
		v84 = a2.wrapping_sub(v83);
		v85 = add64(v82, splat64(v84 as u64));
		v86 = fla((fp as u64).wrapping_add(0), 4);
		v87 = (fp as u64).wrapping_add(0);
		v88 = a3.wrapping_sub(v87);
		v89 = add64(v86, splat64(v88 as u64));
		v16 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v5), R([vdupq_n_u32(0); 2]));
		v17 = v16;
		v18 = and_r(v5, v17);
		v19 = bic_r(v5, v18);
		v20 = any(&v19);
		if v20 {
			v22 = lda_u64(a0, v19);
			v24 = lda_u32_o(add64(v22, splat64(220u64 as u64)), v19);
			v25 = ceq_r(v24, splat(0u32 as u32));
			v26 = v25;
			v27 = bic_r(v19, v26);
			v31 = orr_r(v25, cge_r(splat(a1 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v24.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) })));
			v32 = and_r(v19, v31);
			v33 = orr_r(v18, v32);
			v34 = bic_r(v19, v33);
			v35 = any(&v34);
			if v35 {
				v40 = lda_u64(a0, v34);
				v41 = (!0u32);
				v43 = (((216u32 & v41)) as i64);
				v45 = lda_u32_o(add64(v40, splat64(216u64 as u64)), v34);
				v49 = lo::<2, 4>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((1i64 as i64) as u64))));
				v51 = add_r(v49, splat(8u32.wrapping_mul(a1) as u32));
				v52 = lda_u64(a0, v34);
				v56 = lda_u32_o(add64(v52, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
				v58 = ceq_r(v56, splat(0u32 as u32));
				v59 = and_r(v34, v58);
				v60 = orr_r(v33, v59);
				v61 = bic_r(v34, v60);
				v62 = any(&v61);
				if v62 {
					v65 = lda_u64(a0, v61);
					v67 = cat_w(and_r(v51, splat(v41 as u32)), R([vdupq_n_u32(0); 2]));
					v70 = lda_u32_o(add64(v65, cat_w(v51, R([vdupq_n_u32(0); 2]))), v61);
					{ let v = (lo::<2, 4>(add64(v67, mul64(sx64(v70), splat64((1i64 as i64) as u64))))); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v61, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v84 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = add_r(v76, v56); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v61, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v79 = bsl_r(v61, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v38 = v79;
					break 'b5;
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v38 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v38;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65ae569f7f58787c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: R<4>;
	let mut v14: u32;
	let mut v20: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: bool;
	let mut v21: R<4>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = i1b6830a70e336d8d(cx, fp.wrapping_add(2048), v3, a0, a1, v14);
				v17 = i2cbefc6f0da446a4(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i5f71c87a360e750d(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65bad624e08db9d6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v182: R<2>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: i64;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v216: R<4>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v236: R<4>;
	let mut v242: R<2>;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<4>;
	let mut v292: u64;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v272: R<2>;
	let mut v273: R<4>;
	let mut v279: R<4>;
	let mut v286: R<2>;
	let mut v288: R<4>;
	let mut v289: R<2>;
	let mut v274: R<2>;
	let mut v276: R<4>;
	'b5: {
		v3 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v3, v31);
		v33 = bic_r(v3, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v37 = ceq_r(a3, splat(6u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v45 = lda_u64(add64(a1, splat64(16u64 as u64)), v38);
					v47 = ceq_r(a5, splat(1u32 as u32));
					v48 = bic_r(v38, v47);
					v52 = lda_u32_o(add64(v45, cat_w(bsl_r(v48, splat(324u32 as u32), splat(320u32 as u32)), R([vdupq_n_u32(0); 2]))), v38);
					v54 = bsl_w(v38, cat_w(v52, R([vdupq_n_u32(0); 2])), a2);
					v55 = orr_r(v32, v38);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v32, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v33, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = cle_r(a3, splat(1u32 as u32));
					v64 = ceq_r(a5, splat(2u32 as u32));
					v66 = and_r(v63, v64);
					v67 = and_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = i9f07df18b1ab11c1(cx, fp.wrapping_add(3584), v67, a1, a4);
						v77 = lda_u32_o(add64(a0, cat_w(add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), and_r(v71, splat(65535u32 as u32)))), R([vdupq_n_u32(0); 2]))), v67);
						v79 = bsl_w(v67, cat_w(v77, R([vdupq_n_u32(0); 2])), v59);
						v80 = orr_r(v58, v67);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v58, v59);
						break 'b11;
					}
				}
				v85 = bic_r(v60, v83);
				v86 = any(&v85);
				if v86 {
					'b16: {
						v88 = ceq_r(a3, splat(0u32 as u32));
						v89 = ceq_r(a5, splat(3u32 as u32));
						v91 = and_r(v88, v89);
						v92 = and_r(v85, v91);
						v93 = any(&v92);
						if v93 {
							v96 = add64(a1, splat64(8u64 as u64));
							v97 = lda_u64(v96, v92);
							v98 = add64(a1, splat64(40u64 as u64));
							v99 = lda_u64(v96, v92);
							v100 = iefe6387945c9e778(cx, fp.wrapping_add(2560), v92, v97, v98, v99, a4);
							v102 = bsl_w(v92, cat_w(v100, R([vdupq_n_u32(0); 2])), v84);
							v103 = orr_r(v83, v92);
							(v106, v107) = (v103, v102);
							break 'b16;
						} else {
							(v106, v107) = (v83, v84);
							break 'b16;
						}
					}
					v108 = bic_r(v85, v106);
					v109 = any(&v108);
					if v109 {
						'b21: {
							v113 = and_r(v88, ceq_r(a5, splat(4u32 as u32)));
							v114 = and_r(v108, v113);
							v115 = any(&v114);
							if v115 {
								v118 = add64(a1, splat64(8u64 as u64));
								v119 = lda_u64(v118, v114);
								v120 = add64(a1, splat64(40u64 as u64));
								v121 = lda_u64(v118, v114);
								v122 = ie8d768d7e14a560a(cx, fp.wrapping_add(2560), v114, v119, v120, v121, a4);
								v124 = bsl_w(v114, cat_w(v122, R([vdupq_n_u32(0); 2])), v107);
								v125 = orr_r(v106, v114);
								(v128, v129) = (v125, v124);
								break 'b21;
							} else {
								(v128, v129) = (v106, v107);
								break 'b21;
							}
						}
						v130 = bic_r(v108, v128);
						v131 = any(&v130);
						if v131 {
							'b26: {
								v133 = ceq_r(a3, splat(2u32 as u32));
								v134 = ceq_r(a3, splat(3u32 as u32));
								v135 = orr_r(v133, v134);
								v138 = and_r(v135, ceq_r(a5, splat(1u32 as u32)));
								v139 = and_r(v130, v138);
								v140 = any(&v139);
								if v140 {
									v143 = add64(a1, splat64(8u64 as u64));
									v144 = lda_u64(v143, v139);
									v145 = add64(a1, splat64(40u64 as u64));
									v146 = lda_u64(v143, v139);
									v147 = i74311c34b6cc4d5e(cx, fp.wrapping_add(4096), v139, v144, v145, v146, a4);
									v149 = ceq_r(v147, splat(4294967295u32 as u32));
									v150 = bic_r(v139, v149);
									v151 = bsl_r(v150, v147, splat(4294967295u32 as u32));
									v153 = ceq_r(v151, splat(4294967295u32 as u32));
									v154 = bic_r(v139, v153);
									v155 = ((-1i64 as i32) as i64);
									v158 = bsl_w(v139, bsl_w(v154, cat_w(v151, R([vdupq_n_u32(0); 2])), splat64(v155 as u64)), v129);
									v159 = orr_r(v128, v139);
									(v162, v163) = (v159, v158);
									break 'b26;
								} else {
									(v162, v163) = (v128, v129);
									break 'b26;
								}
							}
							v164 = bic_r(v130, v162);
							v165 = any(&v164);
							if v165 {
								'b31: {
									v168 = and_r(v133, v64);
									v169 = and_r(v164, v168);
									v170 = any(&v169);
									if v170 {
										v173 = i9f07df18b1ab11c1(cx, fp.wrapping_add(3584), v169, a1, a4);
										v182 = lda_u32_o(add64(a0, cat_w(add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v173, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })))), R([vdupq_n_u32(0); 2]))), v169);
										v184 = bsl_w(v169, cat_w(v182, R([vdupq_n_u32(0); 2])), v163);
										v185 = orr_r(v162, v169);
										(v188, v189) = (v185, v184);
										break 'b31;
									} else {
										(v188, v189) = (v162, v163);
										break 'b31;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									'b38: {
										v194 = and_r(v134, v89);
										v195 = and_r(v190, v194);
										v196 = any(&v195);
										if v196 {
											'b39: {
												v199 = add64(a1, splat64(8u64 as u64));
												v200 = lda_u64(v199, v195);
												v201 = add64(a1, splat64(40u64 as u64));
												v202 = lda_u64(v199, v195);
												v203 = i74311c34b6cc4d5e(cx, fp.wrapping_add(4096), v195, v200, v201, v202, a4);
												v205 = ceq_r(v203, splat(4294967295u32 as u32));
												v206 = bic_r(v195, v205);
												v207 = bsl_r(v206, v203, splat(4294967295u32 as u32));
												v209 = ceq_r(v207, splat(4294967295u32 as u32));
												v210 = bic_r(v195, v209);
												v211 = ((-1i64 as i32) as i64);
												v212 = any(&v210);
												if v212 {
													v220 = icba4c2246d9fef1c(cx, fp.wrapping_add(2560), v210, a1, v207, a4);
													v221 = bsl_w(v210, v220, splat64(v211 as u64));
													v224 = v221;
													break 'b39;
												} else {
													v224 = splat64(v211 as u64);
													break 'b39;
												}
											}
											v225 = bsl_w(v195, v224, v189);
											v226 = orr_r(v188, v195);
											(v215, v216) = (v226, v225);
											break 'b38;
										} else {
											(v215, v216) = (v188, v189);
											break 'b38;
										}
									}
									v217 = bic_r(v190, v215);
									v218 = any(&v217);
									if v218 {
										'b44: {
											v230 = and_r(ceq_r(a3, splat(4u32 as u32)), v64);
											v231 = and_r(v217, v230);
											v232 = any(&v231);
											if v232 {
												v236 = lda_u64(add64(a1, splat64(16u64 as u64)), v231);
												v242 = lda_u32_o(add64(v236, add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a4, R([vdupq_n_u32(0); 2]))))), v231);
												v244 = bsl_w(v231, cat_w(v242, R([vdupq_n_u32(0); 2])), v216);
												v245 = orr_r(v215, v231);
												(v248, v249) = (v245, v244);
												break 'b44;
											} else {
												(v248, v249) = (v215, v216);
												break 'b44;
											}
										}
										v250 = bic_r(v217, v248);
										v251 = any(&v250);
										if v251 {
											'b51: {
												v255 = and_r(ceq_r(a3, splat(5u32 as u32)), v64);
												v256 = and_r(v250, v255);
												v257 = any(&v256);
												if v257 {
													v260 = fla((fp as u64).wrapping_add(1536), 4);
													v292 = (fp as u64).wrapping_add(1536);
													{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v256, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v256, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
													v262 = iddce083d438788f5(cx, fp.wrapping_add(2560), v256, a1, a4, v292);
													v263 = v262;
													v264 = and_r(v256, v263);
													v265 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
													v266 = bsl_w(v264, v265, v249);
													v267 = orr_r(v248, v264);
													v268 = bic_r(v256, v267);
													v269 = any(&v268);
													if v269 {
														v279 = lda_u64(add64(a1, splat64(16u64 as u64)), v268);
														v286 = lda_u32_o(add64(v279, add64(add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a4, R([vdupq_n_u32(0); 2])))), splat64(4u64 as u64))), v268);
														v288 = bsl_w(v268, cat_w(v286, R([vdupq_n_u32(0); 2])), v266);
														v289 = orr_r(v267, v268);
														(v272, v273) = (v289, v288);
														break 'b51;
													} else {
														(v272, v273) = (v267, v266);
														break 'b51;
													}
												} else {
													(v272, v273) = (v248, v249);
													break 'b51;
												}
											}
											v274 = bic_r(v250, v272);
											v276 = bsl_w(v274, cat_w(a4, R([vdupq_n_u32(0); 2])), v273);
											v42 = v276;
											break 'b5;
										} else {
											v42 = v249;
											break 'b5;
										}
									} else {
										v42 = v216;
										break 'b5;
									}
								} else {
									v42 = v189;
									break 'b5;
								}
							} else {
								v42 = v163;
								break 'b5;
							}
						} else {
							v42 = v129;
							break 'b5;
						}
					} else {
						v42 = v107;
						break 'b5;
					}
				} else {
					v42 = v84;
					break 'b5;
				}
			} else {
				v42 = v59;
				break 'b5;
			}
		} else {
			v42 = a2;
			break 'b5;
		}
	}
	return v42;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65ea1272f07a7591(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v25: R<2>;
	let mut v56: R<2>;
	let mut v69: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: R<4>;
	let mut v97: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: u64;
	let mut v198: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v195: u32;
	let mut v262: u64;
	let mut v263: bool;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v213: bool;
	let mut v219: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v216: R<2>;
	let mut v220: R<4>;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v275: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: u32;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v282: u64;
	let mut v283: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v291: bool;
	let mut v250: u32;
	let mut v293: R<2>;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v298: u32;
	let mut v300: u32;
	let mut v306: u32;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v799: R<2>;
	let mut v800: u32;
	let mut v801: R<4>;
	let mut v804: R<4>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v323: bool;
	let mut v802: bool;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v325: R<2>;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v364: R<2>;
	let mut v819: R<2>;
	let mut v343: u32;
	let mut v338: u32;
	let mut v340: R<2>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v810: R<2>;
	let mut v811: u32;
	let mut v812: R<2>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: bool;
	let mut v980: R<2>;
	let mut v355: u32;
	let mut v361: u32;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v427: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: bool;
	let mut v873: u32;
	let mut v874: u64;
	let mut v875: u32;
	let mut v876: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v880: R<2>;
	let mut v883: R<4>;
	let mut v975: u32;
	let mut v976: R<2>;
	let mut v402: R<2>;
	let mut v432: bool;
	let mut v428: R<2>;
	let mut v833: u32;
	let mut v840: u32;
	let mut v843: R<2>;
	let mut v846: R<2>;
	let mut v884: bool;
	let mut v977: u32;
	let mut v381: u32;
	let mut v387: u32;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v886: u32;
	let mut v887: R<2>;
	let mut v888: R<4>;
	let mut v965: u32;
	let mut v987: bool;
	let mut v1004: R<2>;
	let mut v1071: u32;
	let mut v1072: R<4>;
	let mut v1074: R<4>;
	let mut v396: u32;
	let mut v397: u64;
	let mut v416: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: u32;
	let mut v442: u32;
	let mut v443: u32;
	let mut v444: bool;
	let mut v851: u32;
	let mut v852: u32;
	let mut v854: R<2>;
	let mut v857: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v991: u32;
	let mut v997: u64;
	let mut v1001: R<2>;
	let mut v1005: R<4>;
	let mut v1006: R<2>;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: R<2>;
	let mut v1012: bool;
	let mut v412: u32;
	let mut v405: u64;
	let mut v406: u64;
	let mut v410: u32;
	let mut v419: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v858: R<2>;
	let mut v859: bool;
	let mut v900: u32;
	let mut v907: u32;
	let mut v910: R<2>;
	let mut v913: R<2>;
	let mut v1014: R<2>;
	let mut v1015: R<4>;
	let mut v1016: R<2>;
	let mut v1019: R<2>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1027: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<4>;
	let mut v1033: R<4>;
	let mut v1034: R<4>;
	let mut v1035: R<4>;
	let mut v1036: R<4>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v1044: R<2>;
	let mut v1093: R<2>;
	let mut v1351: u64;
	let mut v1352: u64;
	let mut v414: R<2>;
	let mut v458: R<2>;
	let mut v459: u32;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v861: u32;
	let mut v914: R<2>;
	let mut v915: R<2>;
	let mut v916: bool;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1050: R<2>;
	let mut v1052: R<4>;
	let mut v1056: R<2>;
	let mut v1078: u32;
	let mut v1079: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1097: R<2>;
	let mut v1098: R<2>;
	let mut v1099: bool;
	let mut v462: u32;
	let mut v464: u32;
	let mut v469: u32;
	let mut v473: u32;
	let mut v474: bool;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: bool;
	let mut v918: u32;
	let mut v919: u32;
	let mut v921: R<2>;
	let mut v924: R<2>;
	let mut v1059: u32;
	let mut v1080: R<4>;
	let mut v1081: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<4>;
	let mut v1086: R<2>;
	let mut v1089: R<2>;
	let mut v1090: R<2>;
	let mut v1091: bool;
	let mut v1172: u32;
	let mut v1173: u64;
	let mut v1174: u32;
	let mut v1175: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1179: R<2>;
	let mut v1182: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v581: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v929: bool;
	let mut v1106: R<4>;
	let mut v1107: R<2>;
	let mut v1108: R<4>;
	let mut v1109: R<4>;
	let mut v1110: R<4>;
	let mut v1111: R<4>;
	let mut v1112: R<4>;
	let mut v1113: R<2>;
	let mut v1115: R<2>;
	let mut v1118: R<2>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v934: R<2>;
	let mut v939: R<2>;
	let mut v940: R<2>;
	let mut v941: bool;
	let mut v944: R<2>;
	let mut v945: R<4>;
	let mut v1119: u32;
	let mut v1184: u32;
	let mut v1185: R<2>;
	let mut v1186: R<4>;
	let mut v1343: u32;
	let mut v490: u32;
	let mut v566: u32;
	let mut v592: u64;
	let mut v593: bool;
	let mut v947: u32;
	let mut v948: u32;
	let mut v950: R<2>;
	let mut v951: u32;
	let mut v954: R<4>;
	let mut v1125: bool;
	let mut v1187: R<4>;
	let mut v1188: R<2>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: bool;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v509: bool;
	let mut v597: R<2>;
	let mut v957: u32;
	let mut v1129: R<2>;
	let mut v1132: R<2>;
	let mut v1122: u32;
	let mut v1199: R<4>;
	let mut v1200: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1204: R<2>;
	let mut v1205: bool;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: R<4>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v513: bool;
	let mut v600: u32;
	let mut v601: u64;
	let mut v604: R<2>;
	let mut v605: u32;
	let mut v1134: R<2>;
	let mut v1136: u32;
	let mut v1143: u32;
	let mut v1144: u32;
	let mut v1148: u32;
	let mut v1149: bool;
	let mut v1215: R<4>;
	let mut v1216: R<2>;
	let mut v1217: R<4>;
	let mut v1218: R<4>;
	let mut v1219: R<4>;
	let mut v1220: R<4>;
	let mut v1221: R<4>;
	let mut v1222: R<2>;
	let mut v1225: R<2>;
	let mut v1211: R<2>;
	let mut v1212: R<2>;
	let mut v1213: bool;
	let mut v558: u32;
	let mut v521: u32;
	let mut v522: u64;
	let mut v524: u32;
	let mut v606: bool;
	let mut v1160: u32;
	let mut v1154: u32;
	let mut v1226: R<2>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1230: bool;
	let mut v1252: u32;
	let mut v1256: R<2>;
	let mut v1257: R<4>;
	let mut v529: u32;
	let mut v532: u32;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v1155: u32;
	let mut v1156: u32;
	let mut v1157: u32;
	let mut v1158: R<2>;
	let mut v1232: R<2>;
	let mut v1233: R<4>;
	let mut v1234: R<2>;
	let mut v1237: R<2>;
	let mut v1239: R<4>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1246: R<2>;
	let mut v1249: R<4>;
	let mut v1259: R<2>;
	let mut v1261: u32;
	let mut v1268: u32;
	let mut v1269: u32;
	let mut v1273: u32;
	let mut v1274: bool;
	let mut v1277: u32;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v625: R<2>;
	let mut v626: bool;
	let mut v1282: u32;
	let mut v1335: u32;
	let mut v536: bool;
	let mut v629: u32;
	let mut v1283: u32;
	let mut v1284: u32;
	let mut v1285: u32;
	let mut v1288: u32;
	let mut v1294: u64;
	let mut v1298: R<2>;
	let mut v1299: R<2>;
	let mut v1301: R<2>;
	let mut v1304: R<4>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v632: R<2>;
	let mut v633: u32;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v1307: u32;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v544: R<2>;
	let mut v636: u32;
	let mut v638: u32;
	let mut v643: u32;
	let mut v647: u32;
	let mut v648: bool;
	let mut v1312: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v1317: u32;
	let mut v1323: u64;
	let mut v1327: R<2>;
	let mut v1328: R<2>;
	let mut v1330: R<2>;
	let mut v1332: R<4>;
	let mut v662: u32;
	let mut v786: u32;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v681: bool;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v685: bool;
	let mut v778: u32;
	let mut v687: u32;
	let mut v688: u32;
	let mut v690: R<2>;
	let mut v695: u32;
	let mut v696: u64;
	let mut v698: u32;
	let mut v703: u32;
	let mut v706: u32;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: bool;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v717: R<2>;
	let mut v719: R<4>;
	let mut v722: R<2>;
	let mut v726: R<2>;
	let mut v730: R<2>;
	let mut v732: R<4>;
	let mut v749: R<2>;
	let mut v750: u32;
	let mut v751: bool;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: bool;
	let mut v766: u32;
	let mut v767: R<2>;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v756: R<2>;
	let mut v758: R<2>;
	let mut v775: u32;
	v25 = k;
	v56 = R([vdupq_n_u32(0); 2]);
	v69 = 0u32;
	v88 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3 as u64)) as *const u32).read_unaligned();
	v92 = (fp as u64).wrapping_add(7936);
	v93 = (fp as u64).wrapping_add(49664);
	ifda0216f638d56dc(cx, fp.wrapping_add(32768), v25, v92.wrapping_sub(v93));
	v96 = fla((fp as u64).wrapping_add(7936), 176);
	v97 = (l64(v96)[first(&v25) & 7] as u64);
	core::ptr::copy((v97 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	v99 = ic2c17aa8155b9af3(cx, fp.wrapping_add(32768), v25, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v103 = ib9bd12cf59c960a7(cx, fp.wrapping_add(32768), v25, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v88) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v90) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v119 = v118.wrapping_add(360u64);
			v120 = (((v119 as u64)) as *const u32).read_unaligned();
			v121 = (v120 != 0u32);
			if v121 {
				v128 = v121;
				break 'b5;
			} else {
				v125 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v126 = (v125 != 0u32);
				v128 = v126;
				break 'b5;
			}
		}
		if v128 {
			return ;
		} else {
			v133 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v138 = (((v117.wrapping_add((((0u32.wrapping_add(v91) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v140 = cge_r(v133, splat(v138 as u32));
			v141 = and_r(v25, v140);
			v142 = bic_r(v25, v141);
			v143 = any(&v142);
			if v143 {
				v146 = cne_r(v133, splat(0u32 as u32));
				v147 = and_r(v142, v146);
				v148 = orr_r(v141, v147);
				v149 = bic_r(v142, v148);
				v150 = any(&v149);
				if v150 {
					'b16: {
						v154 = (((v107.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v155 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v154);
						v157 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v158 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v157);
						v160 = (((v107.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v161 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v160);
						v163 = (((v107.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v164 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v163);
						v166 = (((v107.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v167 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v166);
						v169 = (((v107.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v170 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v169);
						v171 = (((v110 as u64)) as *const u32).read_unaligned();
						v173 = (((v110.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v175 = (((v110.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v177 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v178 = v107.wrapping_add(56u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v179);
						v181 = v107.wrapping_add(60u64);
						v182 = (((v181 as u64)) as *const u32).read_unaligned();
						v183 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v182);
						v185 = (((v107.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v186 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v185);
						v187 = (fp as u64).wrapping_add(22784);
						v188 = (fp as u64).wrapping_add(36352);
						ide45e8533183d9fb(cx, fp.wrapping_add(32768), v149, v107, v180, v183, 5u32, v173, 2u32, v186, v187.wrapping_sub(v188));
						if v150 {
							if ((0u32 < v177)) {
								(v193, v194) = (0u32, splat(0u32 as u32));
								'l17: loop {
									'b25: {
										v195 = i47542366cddb4cd5(cx, fp.wrapping_add(32768), v149, v155, v164, v167, v193, v171, v173);
										if ((v195 != 4294967295u32)) {
											v213 = iacd340f9cc52b0c2(cx, fp.wrapping_add(32768), v149, v155, v164, v167, v193, v171);
											if v213 {
												v216 = add_r(v194, splat(1u32 as u32));
												v219 = v216;
												break 'b25;
											} else {
												v219 = v194;
												break 'b25;
											}
										} else {
											v219 = v194;
											break 'b25;
										}
									}
									'b32: {
										v220 = fla((fp as u64).wrapping_add(26880), 24);
										v221 = (l64(v220)[first(&v149) & 7] as u64);
										v222 = i0519dcd121a44fa0(cx, fp.wrapping_add(32768), v149, v92, v155, v158, v161, v164, v187, v167, v170, v193, v171, v173, v221);
										v223 = (v222 != 4294967295u32);
										if v223 {
											v225 = fla((fp as u64).wrapping_add(26884), 24);
											v226 = ld_u32(((fp as u64).wrapping_add(26884)) as *const u8, iota(0), 24);
											v227 = (((fp as u64).wrapping_add(26884).wrapping_add(first(&v149) as u64 * 24)) as *const u32).read_unaligned();
											v228 = fla((fp as u64).wrapping_add(33792), 1);
											v229 = fla((fp as u64).wrapping_add(34560), 8);
											v230 = fla((fp as u64).wrapping_add(34048), 1);
											v231 = fla((fp as u64).wrapping_add(34816), 8);
											v232 = fla((fp as u64).wrapping_add(34304), 1);
											v233 = (l64(v228)[first(&v149) & 7] as u64);
											v234 = (l64(v229)[first(&v149) & 7] as u64);
											v235 = (l64(v230)[first(&v149) & 7] as u64);
											v236 = (l64(v231)[first(&v149) & 7] as u64);
											v237 = (l64(v232)[first(&v149) & 7] as u64);
											v238 = i59a911171c83287e(cx, fp.wrapping_add(35840), v149, v170, v222, v227, v175, v233, v234, v235, v236, v237);
											v239 = cne_r(ld_u8(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
											v240 = ((((fp as u64).wrapping_add(34304).wrapping_add(first(&v149) as u64 * 1)) as *const u8).read_unaligned() != 0);
											v241 = bsl_r(v149, splat(if v240 { u32::MAX } else { 0 }), splat(if v223 { u32::MAX } else { 0 }));
											v244 = v241;
											break 'b32;
										} else {
											v244 = splat(if v223 { u32::MAX } else { 0 });
											break 'b32;
										}
									}
									v245 = v244;
									v246 = and_r(v149, v245);
									v248 = bsl_r(v246, add_r(v219, splat(1u32 as u32)), v219);
									if v150 {
										v250 = v193.wrapping_add(1u32);
										if v150 {
											if ((v250 < v177)) {
												(v193, v194) = (v250, v248);
												continue 'l17;
											} else {
												v198 = v248;
												break 'b16;
											}
										} else {
											v198 = v248;
											break 'b16;
										}
									} else {
										v198 = v248;
										break 'b16;
									}
								}
							} else {
								v198 = splat(0u32 as u32);
								break 'b16;
							}
						} else {
							v198 = splat(0u32 as u32);
							break 'b16;
						}
					}
					'b22: {
						v199 = (((v178 as u64)) as *const u32).read_unaligned();
						v200 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v149, v92, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = cgt_r(v198, splat(0u32 as u32));
						v204 = v203;
						v205 = and_r(v149, v204);
						v206 = any(&v205);
						if v206 {
							v262 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v202 as u32), v198))), R([vdupq_n_u32(0); 2])))[first(&v205) & 7] as u64);
							v263 = ide5e70a0c2d208a8(cx, fp.wrapping_add(32768), v205, v118, 14u32, v262);
							v265 = bsl_r(v205, splat(if ((!v263)) { u32::MAX } else { 0 }), v203);
							v268 = v265;
							break 'b22;
						} else {
							v268 = v203;
							break 'b22;
						}
					}
					v269 = v268;
					v270 = and_r(v149, v269);
					v271 = orr_r(v148, v270);
					v272 = bic_r(v149, v271);
					v273 = any(&v272);
					if v273 {
						'b35: {
							v275 = (((v178 as u64)) as *const u32).read_unaligned();
							v276 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v272, v92, v275);
							v278 = (((v276.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							if ((v278 != 0u32)) {
								v282 = v276.wrapping_add(360u64);
								v283 = (((v282 as u64)) as *const u32).read_unaligned();
								if ((v283 == 0u32)) {
									'b45: {
										if v273 {
											(v293, v294, v295, v296) = (v272, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l44: loop {
												'b56: {
													v298 = v173.wrapping_mul(8u32).wrapping_add(v294);
													v300 = (((base_on(&v293, (v164.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v306 = (((base_on(&v293, (v164.wrapping_add(((v300.wrapping_add(128u32.wrapping_mul(v298)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													if ((!((v306 != 0u32)))) {
														(v317, v318) = (v295, v296);
														break 'b56;
													} else {
														v323 = any(&v293);
														if v323 {
															v325 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v295);
															v330 = (((v107.wrapping_add((((5u32.wrapping_add(v294) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v331 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v293, v92, v330);
															v333 = (((v331.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
															if ((v333 == 810440018u32)) {
																v338 = (((v331.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																v340 = bsl_r(v293, add_r(v296, splat(v338 as u32)), v296);
																(v317, v318) = (v325, v340);
																break 'b56;
															} else {
																(v317, v318) = (v325, v296);
																break 'b56;
															}
														} else {
															(v317, v318) = (v295, v296);
															break 'b56;
														}
													}
												}
												v319 = bic_r(v293, v271);
												v320 = any(&v319);
												if v320 {
													v343 = v294.wrapping_add(1u32);
													if v320 {
														if ((v343 < 8u32)) {
															(v293, v294, v295, v296) = (v319, v343, v317, v318);
															continue 'l44;
														} else {
															(v310, v311) = (v318, v317);
															break 'b45;
														}
													} else {
														(v310, v311) = (v318, v317);
														break 'b45;
													}
												} else {
													(v310, v311) = (v318, v317);
													break 'b45;
												}
											}
										} else {
											(v310, v311) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b45;
										}
									}
									v312 = bic_r(v272, v271);
									v313 = any(&v312);
									if v313 {
										'b71: {
											if v313 {
												v369 = v164.wrapping_add(320u64);
												v370 = (((v369 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v370)) {
													(v353, v354) = (0u32, v310);
													'l79: loop {
														'b104: {
															v355 = 8u32.wrapping_mul(v353);
															v361 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v355.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															if ((v361 != 4294967295u32)) {
																if ((v361.checked_div(8u32).unwrap_or(0) == v173)) {
																	v381 = (((v164.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																	v387 = (((v164.wrapping_add(((v381.wrapping_add(128u32.wrapping_mul(v361)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v387 != 0u32)) {
																		'b150: {
																			v396 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v355.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v397 = (fp as u64).wrapping_add(32768);
																			core::ptr::copy((v92 as u64) as *const u8, (v397 as u64) as *mut u8, 176);
																			if ((v396 == 4294967295u32)) {
																				v412 = 0u32;
																				break 'b150;
																			} else {
																				v405 = (fp as u64).wrapping_add(38656);
																				v406 = (fp as u64).wrapping_add(50688);
																				icfbae61927599657(cx, fp.wrapping_add(41984), v312, v397, v396, v405.wrapping_sub(v406));
																				v410 = (((v405.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																				v412 = v410;
																				break 'b150;
																			}
																		}
																		v414 = bsl_r(v312, add_r(v354, splat(v412 as u32)), v354);
																		v402 = v414;
																		break 'b104;
																	} else {
																		v402 = v354;
																		break 'b104;
																	}
																} else {
																	v402 = v354;
																	break 'b104;
																}
															} else {
																v402 = v354;
																break 'b104;
															}
														}
														if v313 {
															v416 = v353.wrapping_add(1u32);
															if v313 {
																v419 = (((v369 as u64)) as *const u32).read_unaligned();
																if ((v416 < v419)) {
																	(v353, v354) = (v416, v402);
																	continue 'l79;
																} else {
																	v364 = v402;
																	break 'b71;
																}
															} else {
																v364 = v402;
																break 'b71;
															}
														} else {
															v364 = v402;
															break 'b71;
														}
													}
												} else {
													v364 = v310;
													break 'b71;
												}
											} else {
												v364 = v310;
												break 'b71;
											}
										}
										'b93: {
											v365 = v311;
											v366 = and_r(v312, v365);
											v367 = any(&v366);
											if v367 {
												(v430, v431) = (v366, splat(16u32 as u32));
												'l92: loop {
													'b122: {
														v432 = any(&v430);
														if v432 {
															v448 = clt_r(v431, mul_r(splat(2u32 as u32), v364));
															v449 = and_r(v430, v448);
															v450 = any(&v449);
															if v450 {
																v454 = bsl_r(v449, mul_r(v431, splat(2u32 as u32)), v431);
																v455 = bic_r(v449, v271);
																(v430, v431) = (v455, v454);
																continue 'l92;
															} else {
																break 'b122;
															}
														} else {
															break 'b122;
														}
													}
													'b155: {
														v434 = bic_r(v366, v271);
														v436 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v431));
														v437 = add_r(v436, splat(4u32 as u32));
														v438 = add_r(v437, splat(160u32 as u32));
														v440 = (((base_on(&v434, (v155.wrapping_add(552u64) as u64)) as u64)) as *const u32).read_unaligned();
														v442 = (((base_on(&v434, (v155.wrapping_add(560u64) as u64)) as u64)) as *const u32).read_unaligned();
														v443 = v440.wrapping_add(v442);
														v444 = any(&v434);
														if v444 {
															if ((0u32 < v443)) {
																(v458, v459, v460, v461) = (v434, 0u32, splat(0u32 as u32), v438);
																'l165: loop {
																	'b193: {
																		v462 = i4ec0a0fce2272cf7(cx, fp.wrapping_add(32768), v458, v155, v459);
																		v464 = (((base_on(&v458, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
																		v469 = (((base_on(&v458, (v155.wrapping_add(((v464.wrapping_add(4u32.wrapping_mul(v462)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v473 = (((base_on(&v458, (v155.wrapping_add(((v469.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		v474 = any(&v458);
																		if v474 {
																			if ((1u32 < v473)) {
																				(v486, v487, v488, v489) = (v458, 1u32, v460, v461);
																				'l204: loop {
																					'b232: {
																						v490 = i77189cf97636fab0(cx, fp.wrapping_add(32768), v486, v155, v164, v173, v459, v487);
																						if ((v490 == 0u32)) {
																							(v503, v504) = (v488, v489);
																							break 'b232;
																						} else {
																							v509 = i557f54cffa084135(cx, fp.wrapping_add(32768), v486, v155, v164, v173, v459, v487, v490);
																							if ((!v509)) {
																								(v503, v504) = (v488, v489);
																								break 'b232;
																							} else {
																								v513 = any(&v486);
																								if v513 {
																									'b277: {
																										v521 = (((v107.wrapping_add((((5u32.wrapping_add(((v490.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v522 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v486, v92, v521);
																										v524 = (((v522.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v524 == 810440018u32)) {
																											v529 = (((v522.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v532 = v529;
																											break 'b277;
																										} else {
																											v532 = 0u32;
																											break 'b277;
																										}
																									}
																									(v534, v535) = (v486, splat(16u32 as u32));
																									'l288: loop {
																										'b309: {
																											v536 = any(&v534);
																											if v536 {
																												v548 = clt_r(v535, splat(2u32.wrapping_mul(v532) as u32));
																												v549 = and_r(v534, v548);
																												v550 = any(&v549);
																												if v550 {
																													v554 = bsl_r(v549, mul_r(v535, splat(2u32 as u32)), v535);
																													v555 = bic_r(v549, v271);
																													(v534, v535) = (v555, v554);
																													continue 'l288;
																												} else {
																													break 'b309;
																												}
																											} else {
																												break 'b309;
																											}
																										}
																										v538 = bic_r(v486, v271);
																										v540 = bsl_r(v538, add_r(v488, splat(1u32 as u32)), v488);
																										v544 = bsl_r(v538, add_r(v489, mul_r(splat(4u32 as u32), add_r(v535, splat(v532 as u32)))), v489);
																										(v503, v504) = (v540, v544);
																										break 'b232;
																									}
																								} else {
																									(v503, v504) = (v488, v489);
																									break 'b232;
																								}
																							}
																						}
																					}
																					v505 = bic_r(v486, v271);
																					v506 = any(&v505);
																					if v506 {
																						v558 = v487.wrapping_add(1u32);
																						if v506 {
																							if ((v558 < v473)) {
																								(v486, v487, v488, v489) = (v505, v558, v503, v504);
																								continue 'l204;
																							} else {
																								(v493, v494) = (v503, v504);
																								break 'b193;
																							}
																						} else {
																							(v493, v494) = (v503, v504);
																							break 'b193;
																						}
																					} else {
																						(v493, v494) = (v503, v504);
																						break 'b193;
																					}
																				}
																			} else {
																				(v493, v494) = (v460, v461);
																				break 'b193;
																			}
																		} else {
																			(v493, v494) = (v460, v461);
																			break 'b193;
																		}
																	}
																	v495 = bic_r(v458, v271);
																	v496 = any(&v495);
																	if v496 {
																		v566 = v459.wrapping_add(1u32);
																		if v496 {
																			if ((v566 < v443)) {
																				(v458, v459, v460, v461) = (v495, v566, v493, v494);
																				continue 'l165;
																			} else {
																				(v476, v477) = (v493, v494);
																				break 'b155;
																			}
																		} else {
																			(v476, v477) = (v493, v494);
																			break 'b155;
																		}
																	} else {
																		(v476, v477) = (v493, v494);
																		break 'b155;
																	}
																}
															} else {
																(v476, v477) = (splat(0u32 as u32), v438);
																break 'b155;
															}
														} else {
															(v476, v477) = (splat(0u32 as u32), v438);
															break 'b155;
														}
													}
													v478 = bic_r(v434, v271);
													v479 = any(&v478);
													if v479 {
														'b194: {
															v575 = cgt_r(v476, splat(8u32 as u32));
															v576 = and_r(v478, v575);
															v577 = any(&v576);
															if v577 {
																{ let mut b = bits(&v576); if b != 0 { let a = [(v276.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																(((v119 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v584 = orr_r(v271, v576);
																v587 = v584;
																break 'b194;
															} else {
																v587 = v271;
																break 'b194;
															}
														}
														v588 = bic_r(v478, v587);
														v589 = any(&v588);
														if v589 {
															v592 = (l64(cat_w(v477, R([vdupq_n_u32(0); 2])))[first(&v588) & 7] as u64);
															v593 = ide5e70a0c2d208a8(cx, fp.wrapping_add(32768), v588, v118, 15u32, v592);
															if ((!v593)) {
																v597 = orr_r(v587, v588);
																v427 = v597;
																break 'b93;
															} else {
																if v589 {
																	v600 = (((v181 as u64)) as *const u32).read_unaligned();
																	v601 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v588, v92, v600);
																	(v604, v605) = (v588, 0u32);
																	'l251: loop {
																		'b280: {
																			v606 = any(&v604);
																			if v606 {
																				v615 = clt_r(splat(v605 as u32), v431);
																				v616 = and_r(v604, v615);
																				v617 = any(&v616);
																				if v617 {
																					(((v601.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v605)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v625 = bic_r(v616, v587);
																					v626 = any(&v625);
																					if v626 {
																						v629 = v605.wrapping_add(1u32);
																						(v604, v605) = (v625, v629);
																						continue 'l251;
																					} else {
																						break 'b280;
																					}
																				} else {
																					break 'b280;
																				}
																			} else {
																				break 'b280;
																			}
																		}
																		'b302: {
																			(((v601.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v431)[last(&v588)] as u32));
																			stg_u32_o((0u64.wrapping_add((v601 as u64))) as *mut u8, v436, 1, v588, v476);
																			if v589 {
																				if ((0u32 < v443)) {
																					(v632, v633, v634, v635) = (v588, 0u32, splat(0u32 as u32), v438);
																					'l310: loop {
																						'b321: {
																							v636 = i4ec0a0fce2272cf7(cx, fp.wrapping_add(32768), v632, v155, v633);
																							v638 = (((base_on(&v632, (v155.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
																							v643 = (((base_on(&v632, (v155.wrapping_add(((v638.wrapping_add(4u32.wrapping_mul(v636)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v647 = (((base_on(&v632, (v155.wrapping_add(((v643.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																							v648 = any(&v632);
																							if v648 {
																								if ((1u32 < v647)) {
																									(v658, v659, v660, v661) = (v632, 1u32, v634, v635);
																									'l324: loop {
																										'b331: {
																											v662 = i77189cf97636fab0(cx, fp.wrapping_add(32768), v658, v155, v164, v173, v633, v659);
																											if ((v662 == 0u32)) {
																												(v675, v676) = (v660, v661);
																												break 'b331;
																											} else {
																												v681 = i557f54cffa084135(cx, fp.wrapping_add(32768), v658, v155, v164, v173, v633, v659, v662);
																												if ((!v681)) {
																													(v675, v676) = (v660, v661);
																													break 'b331;
																												} else {
																													v685 = any(&v658);
																													if v685 {
																														'b346: {
																															v687 = v662.wrapping_sub(1u32);
																															v688 = (v687 & 255u32);
																															v690 = add_r(v437, mul_r(splat(20u32 as u32), v660));
																															v695 = (((v107.wrapping_add((((5u32.wrapping_add(v688) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v696 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v658, v92, v695);
																															v698 = (((v696.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v698 == 810440018u32)) {
																																v703 = (((v696.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v706 = v703;
																																break 'b346;
																															} else {
																																v706 = 0u32;
																																break 'b346;
																															}
																														}
																														(v708, v709) = (v658, splat(16u32 as u32));
																														'l347: loop {
																															'b352: {
																																v710 = any(&v708);
																																if v710 {
																																	v739 = clt_r(v709, splat(2u32.wrapping_mul(v706) as u32));
																																	v740 = and_r(v708, v739);
																																	v741 = any(&v740);
																																	if v741 {
																																		v745 = bsl_r(v740, mul_r(v709, splat(2u32 as u32)), v709);
																																		v746 = bic_r(v740, v587);
																																		(v708, v709) = (v746, v745);
																																		continue 'l347;
																																	} else {
																																		break 'b352;
																																	}
																																} else {
																																	break 'b352;
																																}
																															}
																															v712 = bic_r(v658, v587);
																															v713 = add_r(v690, splat(0u32 as u32));
																															{ let i = words2(v713); stj_u32(v712, splat(v688 as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v717 = add_r(v690, splat(4u32 as u32));
																															v719 = add64(splat64(v601 as u64), cat_w(v717, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v717); stj_u32(v712, splat(v687.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v722 = add_r(v690, splat(8u32 as u32));
																															{ let i = words2(v722); stj_u32(v712, v709, |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v726 = add_r(v690, splat(12u32 as u32));
																															{ let i = words2(v726); stj_u32(v712, v661, |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v730 = add_r(v690, splat(16u32 as u32));
																															v732 = add64(splat64(v601 as u64), cat_w(v730, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v730); stj_u32(v712, add_r(v661, mul_r(splat(4u32 as u32), v709)), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v749, v750) = (v712, 0u32);
																															'l353: loop {
																																'b358: {
																																	v751 = any(&v749);
																																	if v751 {
																																		v761 = clt_r(splat(v750 as u32), v709);
																																		v762 = and_r(v749, v761);
																																		v763 = any(&v762);
																																		if v763 {
																																			v766 = 4u32.wrapping_mul(v750);
																																			v767 = add_r(v661, splat(v766 as u32));
																																			{ let i = words2(v767); stj_u32(v762, splat(0u32 as u32), |j| ((0u64.wrapping_add((v601 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v771 = bic_r(v762, v587);
																																			v772 = any(&v771);
																																			if v772 {
																																				v775 = v750.wrapping_add(1u32);
																																				(v749, v750) = (v771, v775);
																																				continue 'l353;
																																			} else {
																																				break 'b358;
																																			}
																																		} else {
																																			break 'b358;
																																		}
																																	} else {
																																		break 'b358;
																																	}
																																}
																																v756 = bsl_r(v712, add_r(v661, mul_r(splat(4u32 as u32), add_r(v709, splat(v706 as u32)))), v661);
																																v758 = bsl_r(v712, add_r(v660, splat(1u32 as u32)), v660);
																																(v675, v676) = (v758, v756);
																																break 'b331;
																															}
																														}
																													} else {
																														(v675, v676) = (v660, v661);
																														break 'b331;
																													}
																												}
																											}
																										}
																										v677 = bic_r(v658, v587);
																										v678 = any(&v677);
																										if v678 {
																											v778 = v659.wrapping_add(1u32);
																											if v678 {
																												if ((v778 < v647)) {
																													(v658, v659, v660, v661) = (v677, v778, v675, v676);
																													continue 'l324;
																												} else {
																													(v665, v666) = (v675, v676);
																													break 'b321;
																												}
																											} else {
																												(v665, v666) = (v675, v676);
																												break 'b321;
																											}
																										} else {
																											(v665, v666) = (v675, v676);
																											break 'b321;
																										}
																									}
																								} else {
																									(v665, v666) = (v634, v635);
																									break 'b321;
																								}
																							} else {
																								(v665, v666) = (v634, v635);
																								break 'b321;
																							}
																						}
																						v667 = bic_r(v632, v587);
																						v668 = any(&v667);
																						if v668 {
																							v786 = v633.wrapping_add(1u32);
																							if v668 {
																								if ((v786 < v443)) {
																									(v632, v633, v634, v635) = (v667, v786, v665, v666);
																									continue 'l310;
																								} else {
																									break 'b302;
																								}
																							} else {
																								break 'b302;
																							}
																						} else {
																							break 'b302;
																						}
																					}
																				} else {
																					break 'b302;
																				}
																			} else {
																				break 'b302;
																			}
																		}
																		v650 = bic_r(v588, v587);
																		v651 = any(&v650);
																		if v651 {
																			(((v282 as u64)) as *mut u32).write_unaligned((words2(v431)[last(&v650)] as u32));
																			v427 = v587;
																			break 'b93;
																		} else {
																			v427 = v587;
																			break 'b93;
																		}
																	}
																} else {
																	v427 = v587;
																	break 'b93;
																}
															}
														} else {
															v427 = v587;
															break 'b93;
														}
													} else {
														v427 = v271;
														break 'b93;
													}
												}
											} else {
												v427 = v271;
												break 'b93;
											}
										}
										v428 = bic_r(v312, v427);
										(v289, v290) = (v428, v427);
										break 'b35;
									} else {
										(v289, v290) = (v312, v271);
										break 'b35;
									}
								} else {
									(v289, v290) = (v272, v271);
									break 'b35;
								}
							} else {
								(v289, v290) = (v272, v271);
								break 'b35;
							}
						}
						v291 = any(&v289);
						if v291 {
							'b55: {
								if v291 {
									(v799, v800, v801) = (v289, 0u32, splat64(0u64 as u64));
									'l54: loop {
										'b74: {
											v802 = any(&v799);
											if v802 {
												if ((0u32 < v177)) {
													(v810, v811, v812) = (v799, 0u32, splat(0u32 as u32));
													'l82: loop {
														'b107: {
															v813 = i84491d099c60fb4e(cx, fp.wrapping_add(32768), v810, v92, v155, v158, v161, v164, v187, v167, v170, v811, v171, v173);
															v814 = cne_r(v813, splat(4294967295u32 as u32));
															v815 = v814;
															v816 = and_r(v810, v815);
															v817 = any(&v816);
															if v817 {
																v833 = i6b267729c9f94034(cx, fp.wrapping_add(34816), v816, v155, v164, v167, v811, v171);
																v840 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v833).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v843 = bsl_r(v816, splat(if ((v840.checked_rem(8u32).unwrap_or(0) == v800)) { u32::MAX } else { 0 }), v814);
																v846 = v843;
																break 'b107;
															} else {
																v846 = v814;
																break 'b107;
															}
														}
														'b139: {
															v847 = v846;
															v848 = and_r(v810, v847);
															v849 = any(&v848);
															if v849 {
																v851 = (words2(v813)[first(&v848) & 7] as u32);
																v852 = i389c325135d3dbec(cx, fp.wrapping_add(32768), v848, v170, v851);
																v854 = bsl_r(v848, add_r(v812, splat(v852 as u32)), v812);
																v857 = v854;
																break 'b139;
															} else {
																v857 = v812;
																break 'b139;
															}
														}
														v858 = bic_r(v810, v290);
														v859 = any(&v858);
														if v859 {
															v861 = v811.wrapping_add(1u32);
															if v859 {
																if ((v861 < v177)) {
																	(v810, v811, v812) = (v858, v861, v857);
																	continue 'l82;
																} else {
																	v819 = v857;
																	break 'b74;
																}
															} else {
																v819 = v857;
																break 'b74;
															}
														} else {
															v819 = v857;
															break 'b74;
														}
													}
												} else {
													v819 = splat(0u32 as u32);
													break 'b74;
												}
											} else {
												v819 = splat(0u32 as u32);
												break 'b74;
											}
										}
										'b98: {
											v820 = bic_r(v799, v290);
											v822 = ceq_r(v819, splat(0u32 as u32));
											v823 = and_r(v820, v822);
											v824 = bic_r(v820, v823);
											v825 = bic_r(v824, v290);
											v826 = any(&v825);
											if v826 {
												v873 = (((v107.wrapping_add((((5u32.wrapping_add(v800) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v874 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v825, v92, v873);
												v875 = (words2(v819)[first(&v825) & 7] as u32);
												v876 = i18f16da3a62ee763(cx, fp.wrapping_add(32768), v825, v874, v875);
												v878 = ceq_r(v876, splat(4294967295u32 as u32));
												v879 = bic_r(v825, v878);
												v880 = bsl_r(v879, v876, splat(268435455u32 as u32));
												if v826 {
													if ((0u32 < v177)) {
														(v886, v887, v888) = (0u32, v880, v801);
														'l125: loop {
															'b158: {
																v889 = i84491d099c60fb4e(cx, fp.wrapping_add(32768), v825, v92, v155, v158, v161, v164, v187, v167, v170, v886, v171, v173);
																v890 = ceq_r(v889, splat(4294967295u32 as u32));
																v891 = v890;
																v892 = bic_r(v825, v891);
																v893 = any(&v892);
																if v893 {
																	v900 = i6b267729c9f94034(cx, fp.wrapping_add(34816), v892, v155, v164, v167, v886, v171);
																	v907 = (((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v900).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v910 = bsl_r(v892, splat(if ((v907.checked_rem(8u32).unwrap_or(0) != v800)) { u32::MAX } else { 0 }), v890);
																	v913 = v910;
																	break 'b158;
																} else {
																	v913 = v890;
																	break 'b158;
																}
															}
															'b183: {
																v914 = v913;
																v915 = bic_r(v825, v914);
																v916 = any(&v915);
																if v916 {
																	v918 = (words2(v889)[first(&v915) & 7] as u32);
																	v919 = i389c325135d3dbec(cx, fp.wrapping_add(32768), v915, v170, v918);
																	v921 = bsl_r(v915, splat(if ((v919 == 0u32)) { u32::MAX } else { 0 }), v913);
																	v924 = v921;
																	break 'b183;
																} else {
																	v924 = v913;
																	break 'b183;
																}
															}
															'b211: {
																v925 = v924;
																v926 = and_r(v825, v925);
																v927 = bic_r(v825, v926);
																v928 = bic_r(v927, v290);
																v929 = any(&v928);
																if v929 {
																	v934 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v889), splat(3u32 as u32))));
																	{ let i = words2(v934); stj_u32(v928, v887, |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v939 = cne_r(v887, splat(268435455u32 as u32));
																	v940 = and_r(v928, v939);
																	v941 = any(&v940);
																	if v941 {
																		v947 = (words2(v889)[first(&v940) & 7] as u32);
																		v948 = i389c325135d3dbec(cx, fp.wrapping_add(32768), v940, v170, v947);
																		v950 = bsl_r(v940, add_r(v887, splat(v948 as u32)), v887);
																		v951 = i389c325135d3dbec(cx, fp.wrapping_add(32768), v940, v170, v947);
																		v954 = bsl_w(v940, add64(v888, splat64(((v951 as u64)) as u64)), v888);
																		(v944, v945) = (v950, v954);
																		break 'b211;
																	} else {
																		(v944, v945) = (v887, v888);
																		break 'b211;
																	}
																} else {
																	(v944, v945) = (v887, v888);
																	break 'b211;
																}
															}
															if v826 {
																v957 = v886.wrapping_add(1u32);
																if v826 {
																	if ((v957 < v177)) {
																		(v886, v887, v888) = (v957, v944, v945);
																		continue 'l125;
																	} else {
																		v883 = v945;
																		break 'b98;
																	}
																} else {
																	v883 = v945;
																	break 'b98;
																}
															} else {
																v883 = v945;
																break 'b98;
															}
														}
													} else {
														v883 = v801;
														break 'b98;
													}
												} else {
													v883 = v801;
													break 'b98;
												}
											} else {
												v883 = v801;
												break 'b98;
											}
										}
										v884 = any(&v820);
										if v884 {
											v965 = v800.wrapping_add(1u32);
											if v884 {
												if ((v965 < 8u32)) {
													(v799, v800, v801) = (v820, v965, v883);
													continue 'l54;
												} else {
													v804 = v883;
													break 'b55;
												}
											} else {
												v804 = v883;
												break 'b55;
											}
										} else {
											v804 = v883;
											break 'b55;
										}
									}
								} else {
									v804 = splat64(0u64 as u64);
									break 'b55;
								}
							}
							v805 = bic_r(v289, v290);
							v806 = any(&v805);
							if v806 {
								'b87: {
									if v806 {
										if ((0u32 < v177)) {
											(v975, v976) = (0u32, splat(v202 as u32));
											'l99: loop {
												'b130: {
													v977 = i47542366cddb4cd5(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v975, v171, v173);
													if ((v977 != 4294967295u32)) {
														v987 = iacd340f9cc52b0c2(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v975, v171);
														if v987 {
															v991 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v997 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v991.wrapping_mul(v975).wrapping_add(3u32))) as u64)));
															(((v997 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v976))[last(&v805)] as u32));
															v1001 = bsl_r(v805, add_r(v976, splat(1u32 as u32)), v976);
															v1004 = v1001;
															break 'b130;
														} else {
															v1004 = v976;
															break 'b130;
														}
													} else {
														v1004 = v976;
														break 'b130;
													}
												}
												'b161: {
													v1005 = fla((fp as u64).wrapping_add(27392), 24);
													v1006 = i7834966ad940f95c(cx, fp.wrapping_add(32768), v805, splat64(v92 as u64), splat64(v155 as u64), splat64(v158 as u64), splat64(v161 as u64), splat64(v164 as u64), splat64(v187 as u64), splat64(v167 as u64), splat64(v170 as u64), splat(v975 as u32), v171, v173, v1005);
													v1008 = ceq_r(v1006, splat(4294967295u32 as u32));
													v1009 = and_r(v805, v1008);
													v1010 = bic_r(v805, v1009);
													v1011 = bic_r(v1010, v290);
													v1012 = any(&v1011);
													if v1012 {
														v1014 = i76755c68db15d97a(cx, fp.wrapping_add(32768), v1011, splat64(v170 as u64), v1006);
														v1015 = fla((fp as u64).wrapping_add(27396), 24);
														v1016 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1019 = add_r(v1014, mul_r(splat(8u32 as u32), add_r(v1016, splat(9u32 as u32))));
														{ let i = words2(v1019); stj_u64(v1011, splat64((268435455i64 as i64) as u64), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1023 = i76755c68db15d97a(cx, fp.wrapping_add(32768), v1011, splat64(v170 as u64), v1006);
														v1024 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1027 = add_r(v1023, mul_r(splat(8u32 as u32), add_r(v1024, splat(10u32 as u32))));
														{ let i = words2(v1027); stj_u64(v1011, splat64((268435455i64 as i64) as u64), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1031 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
														v1032 = fla((fp as u64).wrapping_add(33792), 1);
														v1033 = fla((fp as u64).wrapping_add(34560), 8);
														v1034 = fla((fp as u64).wrapping_add(34048), 1);
														v1035 = fla((fp as u64).wrapping_add(34816), 8);
														v1036 = fla((fp as u64).wrapping_add(34304), 1);
														v1037 = ia4b24e6543ea0d0b(cx, fp.wrapping_add(35840), v1011, splat64(v170 as u64), v1006, v1031, v175, v1032, v1033, v1034, v1035, v1036);
														v1038 = cne_r(ld_u8(((fp as u64).wrapping_add(34304)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
														v1039 = v1038;
														v1040 = and_r(v1011, v1039);
														v1041 = any(&v1040);
														if v1041 {
															v1046 = i76755c68db15d97a(cx, fp.wrapping_add(32768), v1040, splat64(v170 as u64), v1006);
															v1047 = ld_u32(((fp as u64).wrapping_add(27396)) as *const u8, iota(0), 24);
															v1050 = add_r(v1046, mul_r(splat(8u32 as u32), add_r(v1047, splat(10u32 as u32))));
															v1052 = add64(splat64(v170 as u64), cat_w(v1050, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v1050); stj_u64(v1040, cat_w(v1004, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1056 = bsl_r(v1040, add_r(v1004, splat(1u32 as u32)), v1004);
															v1044 = v1056;
															break 'b161;
														} else {
															v1044 = v1004;
															break 'b161;
														}
													} else {
														v1044 = v1004;
														break 'b161;
													}
												}
												if v806 {
													v1059 = v975.wrapping_add(1u32);
													if v806 {
														if ((v1059 < v177)) {
															(v975, v976) = (v1059, v1044);
															continue 'l99;
														} else {
															v980 = v1044;
															break 'b87;
														}
													} else {
														v980 = v1044;
														break 'b87;
													}
												} else {
													v980 = v1044;
													break 'b87;
												}
											}
										} else {
											v980 = splat(v202 as u32);
											break 'b87;
										}
									} else {
										v980 = splat(v202 as u32);
										break 'b87;
									}
								}
								if v806 {
									'b132: {
										(((v276.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v980)[last(&v805)] as u32));
										if v806 {
											(v1071, v1072) = (0u32, v804);
											'l131: loop {
												'b164: {
													if v806 {
														if ((0u32 < v177)) {
															(v1078, v1079) = (0u32, splat(0u32 as u32));
															'l174: loop {
																'b199: {
																	v1080 = fla((fp as u64).wrapping_add(27904), 24);
																	v1081 = i7834966ad940f95c(cx, fp.wrapping_add(32768), v805, splat64(v92 as u64), splat64(v155 as u64), splat64(v158 as u64), splat64(v161 as u64), splat64(v164 as u64), splat64(v187 as u64), splat64(v167 as u64), splat64(v170 as u64), splat(v1078 as u32), v171, v173, v1080);
																	v1082 = cne_r(v1081, splat(4294967295u32 as u32));
																	v1083 = v1082;
																	v1084 = and_r(v805, v1083);
																	v1085 = fla((fp as u64).wrapping_add(27920), 24);
																	v1086 = ld_u32(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 24);
																	v1089 = and_r(v1082, ceq_r(v1086, splat(v1071 as u32)));
																	v1090 = and_r(v805, v1089);
																	v1091 = any(&v1090);
																	if v1091 {
																		v1106 = fla((fp as u64).wrapping_add(27908), 24);
																		v1107 = ld_u32(((fp as u64).wrapping_add(27908)) as *const u8, iota(0), 24);
																		v1108 = fla((fp as u64).wrapping_add(33792), 1);
																		v1109 = fla((fp as u64).wrapping_add(34560), 8);
																		v1110 = fla((fp as u64).wrapping_add(34048), 1);
																		v1111 = fla((fp as u64).wrapping_add(34816), 8);
																		v1112 = fla((fp as u64).wrapping_add(34304), 1);
																		v1113 = ia4b24e6543ea0d0b(cx, fp.wrapping_add(35840), v1090, splat64(v170 as u64), v1081, v1107, v175, v1108, v1109, v1110, v1111, v1112);
																		v1115 = bsl_r(v1090, add_r(v1079, v1113), v1079);
																		v1118 = v1115;
																		break 'b199;
																	} else {
																		v1118 = v1079;
																		break 'b199;
																	}
																}
																'b241: {
																	'b227: {
																		v1119 = i47542366cddb4cd5(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v1078, v171, v173);
																		if ((v1119 == v1071)) {
																			v1125 = iacd340f9cc52b0c2(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v1078, v171);
																			if ((!v1125)) {
																				v1129 = add_r(v1118, splat(1u32 as u32));
																				v1132 = v1129;
																				break 'b241;
																			} else {
																				break 'b227;
																			}
																		} else {
																			break 'b227;
																		}
																	}
																	v1122 = ifc13a115e666176a(cx, fp.wrapping_add(32768), v805, v155, v164, v167, v1078, v171, v173);
																	if ((v1122 == v1071)) {
																		'b269: {
																			v1134 = ib27297fac16af0fa(cx, fp.wrapping_add(32768), v805, v92, v155, v158, v161, v164, v187, v167, v170, v1078, v171, v173);
																			v1136 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																			v1143 = (((v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1136.wrapping_mul(v1078).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v1144 = i708fbc1572d69e1f(cx, fp.wrapping_add(32768), v805, v155, v1143, v171);
																			v1148 = (((v155.wrapping_add(((v1144.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v1149 = i53d3b5b9bbe6d04e(cx, fp.wrapping_add(33792), v805, v155, v1144);
																			if v1149 {
																				v1154 = 1u32;
																				break 'b269;
																			} else {
																				v1154 = 0u32;
																				break 'b269;
																			}
																		}
																		v1155 = v1148.wrapping_sub(v1154);
																		v1156 = (words2(v1134)[first(&v805) & 7] as u32);
																		v1157 = i11d734f86030b82f(cx, fp.wrapping_add(32768), v805, v170, v167, v1078, v1156, v1155);
																		v1158 = add_r(v1118, splat(v1157 as u32));
																		v1132 = v1158;
																		break 'b241;
																	} else {
																		v1132 = v1118;
																		break 'b241;
																	}
																}
																if v806 {
																	v1160 = v1078.wrapping_add(1u32);
																	if v806 {
																		if ((v1160 < v177)) {
																			(v1078, v1079) = (v1160, v1132);
																			continue 'l174;
																		} else {
																			v1093 = v1132;
																			break 'b164;
																		}
																	} else {
																		v1093 = v1132;
																		break 'b164;
																	}
																} else {
																	v1093 = v1132;
																	break 'b164;
																}
															}
														} else {
															v1093 = splat(0u32 as u32);
															break 'b164;
														}
													} else {
														v1093 = splat(0u32 as u32);
														break 'b164;
													}
												}
												'b190: {
													v1095 = ceq_r(v1093, splat(0u32 as u32));
													v1096 = and_r(v805, v1095);
													v1097 = bic_r(v805, v1096);
													v1098 = bic_r(v1097, v290);
													v1099 = any(&v1098);
													if v1099 {
														v1172 = (((v107.wrapping_add((((5u32.wrapping_add(v1071) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v1173 = if4efe24dd03617c6(cx, fp.wrapping_add(32768), v1098, v92, v1172);
														v1174 = (words2(v1093)[first(&v1098) & 7] as u32);
														v1175 = i18f16da3a62ee763(cx, fp.wrapping_add(32768), v1098, v1173, v1174);
														v1177 = ceq_r(v1175, splat(4294967295u32 as u32));
														v1178 = bic_r(v1098, v1177);
														v1179 = bsl_r(v1178, v1175, splat(268435455u32 as u32));
														if v1099 {
															if ((0u32 < v177)) {
																(v1184, v1185, v1186) = (0u32, v1179, v1072);
																'l214: loop {
																	'b246: {
																		v1187 = fla((fp as u64).wrapping_add(28416), 24);
																		v1188 = i7834966ad940f95c(cx, fp.wrapping_add(32768), v1098, splat64(v92 as u64), splat64(v155 as u64), splat64(v158 as u64), splat64(v161 as u64), splat64(v164 as u64), splat64(v187 as u64), splat64(v167 as u64), splat64(v170 as u64), splat(v1184 as u32), v171, v173, v1187);
																		v1190 = cne_r(v1188, splat(4294967295u32 as u32));
																		v1191 = and_r(v1098, v1190);
																		v1192 = any(&v1191);
																		if v1192 {
																			'b258: {
																				v1199 = fla((fp as u64).wrapping_add(28432), 24);
																				v1200 = ld_u32(((fp as u64).wrapping_add(28432)) as *const u8, iota(0), 24);
																				v1202 = ceq_r(v1200, splat(v1071 as u32));
																				v1203 = and_r(v1191, v1202);
																				v1204 = bic_r(v1191, v1202);
																				v1205 = any(&v1203);
																				if v1205 {
																					v1215 = fla((fp as u64).wrapping_add(28420), 24);
																					v1216 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 24);
																					v1217 = fla((fp as u64).wrapping_add(33792), 1);
																					v1218 = fla((fp as u64).wrapping_add(34560), 8);
																					v1219 = fla((fp as u64).wrapping_add(34048), 1);
																					v1220 = fla((fp as u64).wrapping_add(34816), 8);
																					v1221 = fla((fp as u64).wrapping_add(34304), 1);
																					v1222 = ia4b24e6543ea0d0b(cx, fp.wrapping_add(35840), v1203, splat64(v170 as u64), v1188, v1216, v175, v1217, v1218, v1219, v1220, v1221);
																					v1225 = v1222;
																					break 'b258;
																				} else {
																					v1225 = splat(v69 as u32);
																					break 'b258;
																				}
																			}
																			v1226 = bsl_r(v1204, splat(0u32 as u32), v1225);
																			v1228 = cgt_r(v1226, splat(0u32 as u32));
																			v1229 = and_r(v1191, v1228);
																			v1230 = any(&v1229);
																			if v1230 {
																				v1232 = i76755c68db15d97a(cx, fp.wrapping_add(32768), v1229, splat64(v170 as u64), v1188);
																				v1233 = fla((fp as u64).wrapping_add(28420), 24);
																				v1234 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 24);
																				v1237 = add_r(v1232, mul_r(splat(8u32 as u32), add_r(v1234, splat(9u32 as u32))));
																				v1239 = add64(splat64(v170 as u64), cat_w(v1237, R([vdupq_n_u32(0); 2])));
																				{ let i = words2(v1237); stj_u64(v1229, cat_w(v1185, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v170 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1243 = cne_r(v1185, splat(268435455u32 as u32));
																				v1244 = and_r(v1229, v1243);
																				v1246 = bsl_r(v1244, add_r(v1185, v1226), v1185);
																				v1249 = bsl_w(v1244, add64(v1186, cat_w(v1226, R([vdupq_n_u32(0); 2]))), v1186);
																				(v1208, v1209, v1210) = (v1191, v1246, v1249);
																				break 'b246;
																			} else {
																				(v1208, v1209, v1210) = (v1191, v1185, v1186);
																				break 'b246;
																			}
																		} else {
																			(v1208, v1209, v1210) = (v56, v1185, v1186);
																			break 'b246;
																		}
																	}
																	'b274: {
																		v1211 = bic_r(v1098, v1208);
																		v1212 = bic_r(v1211, v290);
																		v1213 = any(&v1212);
																		if v1213 {
																			'b285: {
																				v1252 = ifc13a115e666176a(cx, fp.wrapping_add(32768), v1212, v155, v164, v167, v1184, v171, v173);
																				if ((v1252 == v1071)) {
																					'b293: {
																						v1259 = ib27297fac16af0fa(cx, fp.wrapping_add(32768), v1212, v92, v155, v158, v161, v164, v187, v167, v170, v1184, v171, v173);
																						v1261 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1268 = (((v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1261.wrapping_mul(v1184).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v1269 = i708fbc1572d69e1f(cx, fp.wrapping_add(32768), v1212, v155, v1268, v171);
																						v1273 = (((v155.wrapping_add(((v1269.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v1274 = i53d3b5b9bbe6d04e(cx, fp.wrapping_add(33792), v1212, v155, v1269);
																						if v1274 {
																							v1282 = 1u32;
																							break 'b293;
																						} else {
																							v1282 = 0u32;
																							break 'b293;
																						}
																					}
																					v1283 = v1273.wrapping_sub(v1282);
																					v1284 = (words2(v1259)[first(&v1212) & 7] as u32);
																					v1285 = i11d734f86030b82f(cx, fp.wrapping_add(32768), v1212, v170, v167, v1184, v1284, v1283);
																					v1277 = v1285;
																					break 'b285;
																				} else {
																					v1277 = 0u32;
																					break 'b285;
																				}
																			}
																			if ((v1277 > 0u32)) {
																				v1288 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1294 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1288.wrapping_mul(v1184).wrapping_add(3u32))) as u64)));
																				(((v1294 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1209))[last(&v1212)] as u32));
																				v1298 = cne_r(v1209, splat(268435455u32 as u32));
																				v1299 = and_r(v1212, v1298);
																				v1301 = bsl_r(v1299, add_r(v1209, splat(v1277 as u32)), v1209);
																				v1304 = bsl_w(v1299, add64(v1210, splat64(((v1277 as u64)) as u64)), v1210);
																				(v1256, v1257) = (v1301, v1304);
																				break 'b274;
																			} else {
																				if v1213 {
																					v1307 = i47542366cddb4cd5(cx, fp.wrapping_add(32768), v1212, v155, v164, v167, v1184, v171, v173);
																					if ((v1307 != v1071)) {
																						(v1256, v1257) = (v1209, v1210);
																						break 'b274;
																					} else {
																						v1312 = iacd340f9cc52b0c2(cx, fp.wrapping_add(32768), v1212, v155, v164, v167, v1184, v171);
																						if v1312 {
																							(v1256, v1257) = (v1209, v1210);
																							break 'b274;
																						} else {
																							if v1213 {
																								v1317 = (((v167.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																								v1323 = v167.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1317.wrapping_mul(v1184).wrapping_add(3u32))) as u64)));
																								(((v1323 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1209))[last(&v1212)] as u32));
																								v1327 = cne_r(v1209, splat(268435455u32 as u32));
																								v1328 = and_r(v1212, v1327);
																								v1330 = bsl_r(v1328, add_r(v1209, splat(1u32 as u32)), v1209);
																								v1332 = bsl_w(v1328, add64(v1210, splat64(1u64 as u64)), v1210);
																								(v1256, v1257) = (v1330, v1332);
																								break 'b274;
																							} else {
																								(v1256, v1257) = (v1209, v1210);
																								break 'b274;
																							}
																						}
																					}
																				} else {
																					(v1256, v1257) = (v1209, v1210);
																					break 'b274;
																				}
																			}
																		} else {
																			(v1256, v1257) = (v1209, v1210);
																			break 'b274;
																		}
																	}
																	if v1099 {
																		v1335 = v1184.wrapping_add(1u32);
																		if v1099 {
																			if ((v1335 < v177)) {
																				(v1184, v1185, v1186) = (v1335, v1256, v1257);
																				continue 'l214;
																			} else {
																				v1182 = v1257;
																				break 'b190;
																			}
																		} else {
																			v1182 = v1257;
																			break 'b190;
																		}
																	} else {
																		v1182 = v1257;
																		break 'b190;
																	}
																}
															} else {
																v1182 = v1072;
																break 'b190;
															}
														} else {
															v1182 = v1072;
															break 'b190;
														}
													} else {
														v1182 = v1072;
														break 'b190;
													}
												}
												if v806 {
													v1343 = v1071.wrapping_add(1u32);
													if v806 {
														if ((v1343 < 8u32)) {
															(v1071, v1072) = (v1343, v1182);
															continue 'l131;
														} else {
															v1074 = v1182;
															break 'b132;
														}
													} else {
														v1074 = v1182;
														break 'b132;
													}
												} else {
													v1074 = v1182;
													break 'b132;
												}
											}
										} else {
											v1074 = v804;
											break 'b132;
										}
									}
									if v806 {
										v1351 = v276.wrapping_add(344u64);
										v1352 = (((v1351 as u64)) as *const u64).read_unaligned();
										(((v1351 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1352 as u64), v1074))[last(&v805)] as u64));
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
			} else {
				return ;
			}
		}
	}
}

/// `po_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i65ed8f504013bd8e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v12 = clt_r(a2, splat(64u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v12);
		v15 = any(&v13);
		if v15 {
			v18 = lda_u64(add64(a1, splat64(16u64 as u64)), v13);
			v20 = lda_u32(add64(a1, splat64(56u64 as u64)), v13);
			v21 = add_r(v20, splat(1712u32 as u32));
			v26 = lda_u32_o(add64(v18, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v13);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v14);
		if v30 {
			v32 = lda_u64(a1, v14);
			v34 = i04a40b1315c012af(cx, fp.wrapping_add(11776), v14, a0, v32, add64(a1, splat64(72u64 as u64)), a2);
			v35 = bsl_r(v14, v34, v29);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v29;
			break 'b6;
		}
	}
	return v38;
}

/// `live_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i661da239b970912b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v16: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((fp as u64).wrapping_add(7680), 80);
						v26 = (fp as u64).wrapping_add(7680);
						v27 = (fp as u64).wrapping_add(22528);
						i24fd5690fc2e3f96(cx, fp.wrapping_add(13824), v21, a0, v10, v26.wrapping_sub(v27));
						v31 = ld_u32(((fp as u64).wrapping_add(7680).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v32 = bsl_r(v21, v31, v11);
						v33 = iede46514b4e1bee8(cx, fp.wrapping_add(13824), v21, splat64(a0 as u64), v25, a2);
						v34 = cne_r(v33, splat(4294967295u32 as u32));
						v35 = v34;
						v36 = and_r(v21, v35);
						v37 = any(&v36);
						if v37 {
							v40 = ibb9ec9bac089ce05(cx, fp.wrapping_add(13824), v36, a0, a1, v33);
							v41 = bsl_r(v36, v40, v34);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v34;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = and_r(v21, v45);
					v47 = bsl_r(v46, v33, v12);
					v48 = orr_r(v13, v46);
					v49 = bic_r(v21, v48);
					v50 = bsl_r(v49, v32, v10);
					(v9, v10, v11, v12, v13) = (v49, v50, v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

